//! Draws the window and passes clicks and keys on to its state.

mod details;
mod filters;
mod list;
mod menu;
mod messages;
mod mini;
mod search_field;
mod status_bar;
mod summary;
mod toolbar;
mod track;
mod usage;
mod widgets;

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AnyElement, ClipboardItem, Context, Div, Entity, FocusHandle, FontFeatures, Pixels, ScrollHandle,
    SharedString, SystemNotification, Window, WindowHandle, div, prelude::*, px,
};
use jiff::tz::TimeZone;

use super::announcer::Announcer;
use super::fonts::Fonts;
use super::layout::{DetailsPlace, Layout, SummaryStyle, UsagePanel};
use super::search::SearchText;
use super::state::{Expansion, Line, WindowState};
use super::theme::Theme;
use super::update_bar::{self, UpdateBar};
use super::{
    APPLICATION_NAME, ChangeTheme, ChangeTimeRange, ClearFilters, CloseWindow, CopyFolder, ExportCsv,
    FocusNext, FocusPrevious, FocusSearch, ReverseOrder, SelectNext, SelectPrevious, ShowFolder,
    ShowNextStatus, ShowNextTool, SortNextColumn, SortPreviousColumn, ToggleDetails, ToggleDetailsInList,
    ToggleFolder, ToggleGrouping, ToggleMenu, ToggleMiniWindow, WindowFailure, open_mini_window, open_window,
};
use crate::alerts::{self, Alert};
use crate::csv;
use crate::filter::Filter;
use crate::monitor::Snapshot;
use crate::selection::Step;
use crate::sessions::usage::Usage;
use crate::table::Column;
pub use mini::MiniView;

const LINE_HEIGHT: Pixels = px(18.0);
const NOTICE_TIME: Duration = Duration::from_secs(4);
const NO_FILE_DIALOG: &str = "This desktop has no file dialog. \"belfry-agents --csv\" prints the same.";
const EXPORT_NAME: &str = "agents.csv";
/// What the list can be sorted by.
const SORT_COLUMNS: [Column; 6] =
    [Column::Status, Column::Memory, Column::Cpu, Column::Running, Column::LastActivity, Column::Folder];

/// The menu behind the last button of the toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuState {
    Closed,
    Open,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NoticeKind {
    Done,
    Problem,
}

/// What the last action did.
struct Notice {
    kind: NoticeKind,
    text: SharedString,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Monitoring {
    Running,
    Stopped,
}

pub struct MonitorView {
    state: WindowState,
    monitoring: Monitoring,
    pub(super) main_window: Option<WindowHandle<MonitorView>>,
    pub(super) mini_window: Option<WindowHandle<MiniView>>,
    fonts: Fonts,
    zone: TimeZone,
    focus: FocusHandle,
    search: SearchText,
    search_focus: FocusHandle,
    drawn_search: Rc<RefCell<Option<search_field::DrawnText>>>,
    list_scroll: ScrollHandle,
    announcer: Announcer,
    menu: MenuState,
    /// Shown for a few seconds.
    notice: Option<Notice>,
    notices_shown: usize,
    updates: Entity<UpdateBar>,
}

/// What every part of the window needs for drawing.
#[derive(Clone, Copy)]
struct Look {
    theme: Theme,
    layout: Layout,
}

impl MonitorView {
    pub fn new(state: WindowState, cx: &mut Context<Self>) -> Self {
        let fonts = Fonts::choose(&cx.text_system().all_font_names());
        let focus = cx.focus_handle();
        let look = update_look(&Theme::new(state.theme, cx.window_appearance(), fonts));
        let updates = cx.new(|cx| UpdateBar::new(look, focus.clone(), cx));
        Self {
            state,
            monitoring: Monitoring::Running,
            main_window: None,
            mini_window: None,
            fonts,
            zone: TimeZone::system(),
            focus,
            search: SearchText::default(),
            search_focus: cx.focus_handle().tab_stop(true),
            drawn_search: Rc::default(),
            list_scroll: ScrollHandle::new(),
            announcer: Announcer::default(),
            menu: MenuState::Closed,
            notice: None,
            notices_shown: 0,
            updates,
        }
    }

    pub fn enter_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.observe_window_appearance(window, |_, _, cx| cx.notify()).detach();
        self.focus.focus(window, cx);
    }

    pub fn show(&mut self, snapshot: Snapshot, cx: &mut Context<Self>) {
        self.state.show(snapshot);
        self.announce(cx);
        cx.notify();
    }

    pub fn show_usage(&mut self, usage: Usage, cx: &mut Context<Self>) {
        self.state.usage = Some(usage);
        cx.notify();
    }

    pub fn show_that_monitoring_stopped(&mut self, cx: &mut Context<Self>) {
        self.monitoring = Monitoring::Stopped;
        cx.notify();
    }

    fn alerts(&self) -> Vec<Alert> {
        let snapshot = self.state.snapshot();
        let active =
            |snapshot| alerts::active(snapshot, self.state.warn_percent, &self.state.settings.alerts);
        snapshot.map(active).unwrap_or_default()
    }

    /// Only with the notifications the user switched on in the settings.
    fn announce(&mut self, cx: &mut Context<Self>) {
        if !self.state.settings.alerts.notifications {
            return;
        }
        let active = self.alerts();
        for alert in self.announcer.new_ones(&active) {
            cx.show_system_notification(SystemNotification {
                tag: format!("{:?} {:?}", alert.kind, alert.process.map(|(pid, _)| pid)).into(),
                title: APPLICATION_NAME.into(),
                body: alert.text.clone().into(),
                actions: Vec::new(),
            });
        }
    }

    fn change(&mut self, change: impl FnOnce(&mut WindowState), cx: &mut Context<Self>) {
        change(&mut self.state);
        self.scroll_to_selection();
        cx.notify();
    }

    fn scroll_to_selection(&self) {
        let selected = self.state.selected_index();
        let is_selected = |line: &Line| matches!(line, Line::Agent { index, .. } if Some(*index) == selected);
        if let Some(position) = self.state.lines().iter().position(is_selected) {
            self.list_scroll.scroll_to_item(position);
        }
    }

    /// Closes the menu first, because Escape does both.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.menu {
            MenuState::Open => self.close_menu(cx),
            MenuState::Closed => self.clear_filters(window, cx),
        }
    }

    fn close_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = MenuState::Closed;
        cx.notify();
    }

    /// A focused button gets the key instead.
    fn toggle_details_in_list(
        &mut self,
        _: &ToggleDetailsInList,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.focus.is_focused(window) {
            self.change(WindowState::toggle_expansion, cx);
        } else {
            cx.propagate();
        }
    }

    fn toggle_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = match self.menu {
            MenuState::Closed => MenuState::Open,
            MenuState::Open => MenuState::Closed,
        };
        cx.notify();
    }

    fn clear_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.change_filter(|filter| *filter = Filter::default());
        self.clear_search(window, cx);
    }

    fn notify_user(&mut self, kind: NoticeKind, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.notice = Some(Notice { kind, text: text.into() });
        self.notices_shown += 1;
        let shown = self.notices_shown;
        cx.notify();
        cx.spawn(async move |view, cx| {
            cx.background_executor().timer(NOTICE_TIME).await;
            let _ = view.update(cx, |view, cx| {
                // A newer notice has its own time.
                if view.notices_shown == shown {
                    view.notice = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn selected_folder(&self) -> Option<&Path> {
        self.state.selected_row()?.agent.folder.as_deref()
    }

    fn copy_folder(&mut self, cx: &mut Context<Self>) {
        let Some(folder) = self.selected_folder().map(|folder| folder.display().to_string()) else { return };
        cx.write_to_clipboard(ClipboardItem::new_string(folder));
        self.notify_user(NoticeKind::Done, "Folder path copied", cx);
    }

    fn show_folder(&mut self, cx: &mut Context<Self>) {
        match self.selected_folder() {
            Some(folder) if folder.exists() => cx.reveal_path(folder),
            Some(_) => {
                self.notify_user(NoticeKind::Problem, "The folder does not exist any more", cx);
            }
            None => {}
        }
    }

    /// Writes the agents that are shown, so a filter also limits the file.
    fn export_csv(&mut self, cx: &mut Context<Self>) {
        let Some(snapshot) = self.state.shown_snapshot() else { return };
        let text = csv::render(&snapshot, &self.state.settings) + "\r\n";
        let folder = std::env::home_dir().unwrap_or_default();
        let choice = cx.prompt_for_new_path(&folder, Some(EXPORT_NAME));
        cx.spawn(async move |view, cx| {
            let (kind, notice) = match choice.await {
                Ok(Ok(Some(path))) => match std::fs::write(&path, text) {
                    Ok(()) => (NoticeKind::Done, format!("Saved {}", path.display())),
                    Err(error) => (NoticeKind::Problem, format!("Cannot save the file: {error}")),
                },
                Ok(Ok(None)) | Err(_) => return,
                Ok(Err(_)) => (NoticeKind::Problem, NO_FILE_DIALOG.to_owned()),
            };
            let _ = view.update(cx, |view, cx| view.notify_user(kind, notice, cx));
        })
        .detach();
    }

    fn toggle_mini_window(&mut self, cx: &mut Context<Self>) {
        let closed =
            self.mini_window.take().map(|open| open.update(cx, |_, window, _| window.remove_window()));
        if !matches!(closed, Some(Ok(()))) {
            open_mini_window(cx.entity(), cx);
        }
    }

    /// Called by the small window. The large one may have been closed.
    fn bring_main_window(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.main_window else { return };
        let view = cx.entity();
        // The large window shows this view, so it can only be reached after this update.
        cx.defer(move |cx| {
            if open.update(cx, |_, window, _| window.activate_window()).is_err() {
                open_window(view, WindowFailure::IsReported, cx);
            }
        });
    }

    fn look(&self, window: &Window) -> Look {
        let size = window.viewport_size();
        Look {
            theme: Theme::new(self.state.theme, window.appearance(), self.fonts),
            layout: Layout::for_window(size.width.into(), size.height.into(), self.state.expansion),
        }
    }

    fn content(&self, look: &Look, cx: &mut Context<Self>) -> Div {
        let content = div().flex_1().min_h_0().flex().flex_col().bg(look.theme.panel);
        let Some(snapshot) = self.state.snapshot() else {
            return content.child(match self.monitoring {
                Monitoring::Running => messages::loading(look),
                Monitoring::Stopped => messages::failed(look),
            });
        };
        let problem = self.state.settings_problem.as_deref();
        let alerts = self.alerts();
        content
            .child(filters::render(&self.state, look, cx))
            .when(self.monitoring == Monitoring::Stopped, |content| content.child(messages::stopped(look)))
            .children(problem.map(|problem| messages::settings_problem(problem, look)))
            .when(!alerts.is_empty(), |content| content.child(messages::alerts(&alerts, look)))
            .child(self.panels(snapshot, look, cx))
    }

    /// The list, and the details where they have room.
    fn panels(&self, snapshot: &Snapshot, look: &Look, cx: &mut Context<Self>) -> Div {
        let panels = div().flex_1().min_h_0().flex();
        let details = self.details(look, cx);
        match (look.layout.details, details) {
            (_, None) => panels.child(self.main_panel(snapshot, look, cx)),
            (DetailsPlace::Beside, Some(details)) => {
                panels.child(self.main_panel(snapshot, look, cx)).child(details)
            }
            (DetailsPlace::Below, Some(details)) => {
                panels.flex_col().child(self.main_panel(snapshot, look, cx)).child(details)
            }
            (DetailsPlace::InsteadOfList, Some(details)) => panels.child(details),
        }
    }

    fn details(&self, look: &Look, cx: &mut Context<Self>) -> Option<AnyElement> {
        let row = self.state.selected_row().filter(|_| self.state.expansion == Expansion::Open)?;
        Some(details::render(&self.state, row, look, cx).into_any_element())
    }

    fn main_panel(&self, snapshot: &Snapshot, look: &Look, cx: &mut Context<Self>) -> Div {
        let panel = div().flex_1().min_w_0().min_h_0().flex().flex_col();
        let has_summary = look.layout.summary != SummaryStyle::Hidden && !snapshot.rows.is_empty();
        panel
            .when(has_summary, |panel| panel.child(summary::render(&self.state, snapshot, look)))
            .child(if snapshot.rows.is_empty() {
                messages::no_agents(look).into_any_element()
            } else {
                list::render(self, look, cx).into_any_element()
            })
            .when(look.layout.usage == UsagePanel::Shown, |panel| {
                panel.child(usage::render(&self.state, look))
            })
    }

    /// Everything that can be done with the keyboard outside the search field.
    fn with_shortcuts(&self, window_content: Div, cx: &mut Context<Self>) -> Div {
        let window_content = with_state_shortcuts(window_content, cx);
        window_content
            .on_action(cx.listener(|view, _: &ClearFilters, window, cx| view.cancel(window, cx)))
            .on_action(cx.listener(Self::toggle_details_in_list))
            .on_action(cx.listener(|view, _: &ToggleMenu, _, cx| view.toggle_menu(cx)))
            .on_action(cx.listener(|view, _: &ToggleMiniWindow, _, cx| view.toggle_mini_window(cx)))
            .on_action(cx.listener(|view, _: &ExportCsv, _, cx| view.export_csv(cx)))
            .on_action(cx.listener(|view, _: &CopyFolder, _, cx| view.copy_folder(cx)))
            .on_action(cx.listener(|view, _: &ShowFolder, _, cx| view.show_folder(cx)))
            .on_action(cx.listener(|view, _: &FocusSearch, window, cx| view.search_focus.focus(window, cx)))
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
    }
}

fn with_state_shortcuts(window_content: Div, cx: &mut Context<MonitorView>) -> Div {
    fn changing<A: gpui::Action>(
        content: Div,
        change: fn(&mut WindowState),
        cx: &mut Context<MonitorView>,
    ) -> Div {
        content.on_action(cx.listener(move |view, _: &A, _, cx| view.change(change, cx)))
    }
    let content =
        changing::<SelectPrevious>(window_content, |state| state.move_selection(Step::Previous), cx);
    let content = changing::<SelectNext>(content, |state| state.move_selection(Step::Next), cx);
    let content = changing::<ToggleDetails>(content, WindowState::toggle_expansion, cx);
    let content = changing::<SortPreviousColumn>(
        content,
        |state| state.move_sort_column(&SORT_COLUMNS, Step::Previous),
        cx,
    );
    let content =
        changing::<SortNextColumn>(content, |state| state.move_sort_column(&SORT_COLUMNS, Step::Next), cx);
    let content = changing::<ReverseOrder>(content, |state| state.sort_by(state.order().column), cx);
    let content = changing::<ToggleGrouping>(content, WindowState::toggle_grouping, cx);
    let content = changing::<ShowNextStatus>(content, WindowState::show_next_status, cx);
    let content = changing::<ShowNextTool>(content, WindowState::show_next_tool, cx);
    let content = changing::<ToggleFolder>(content, WindowState::toggle_folder, cx);
    let content = changing::<ChangeTimeRange>(content, |state| state.range = state.range.next(), cx);
    changing::<ChangeTheme>(content, |state| state.theme = state.theme.next(), cx)
}

/// The colours for the bar about updates.
fn update_look(theme: &Theme) -> update_bar::Look {
    update_bar::Look {
        background: theme.window,
        border: theme.border,
        text: theme.text,
        accent: theme.accent,
        accent_text: theme.accent_text,
        hover: theme.hover,
    }
}

/// Digits of equal width, so that changing numbers do not move.
fn equal_digits() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)]))
}

/// Fonts, colours and the shortcut for closing, which both windows share.
fn window_base(look: &Look) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .font_family(look.theme.fonts.text)
        .font_features(equal_digits())
        .text_size(widgets::BODY_SIZE)
        .line_height(LINE_HEIGHT)
        .bg(look.theme.window)
        .text_color(look.theme.text)
        .on_action(|_: &CloseWindow, window, _| window.remove_window())
}

impl Render for MonitorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = self.look(window);
        self.updates.update(cx, |bar, _| bar.set_look(update_look(&look.theme)));
        let toolbar = toolbar::render(self, &look, window, cx);
        let content = self.content(&look, cx);
        let status_bar = status_bar::render(self, &look, cx);
        let menu = (self.menu == MenuState::Open).then(|| menu::render(&self.state, &look, cx));
        self.with_shortcuts(window_base(&look), cx)
            .track_focus(&self.focus)
            .relative()
            .child(toolbar)
            .child(content)
            .child(self.updates.clone())
            .child(status_bar)
            .children(menu)
    }
}
