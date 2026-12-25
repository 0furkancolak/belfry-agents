//! The window: opening it, feeding it with snapshots, and closing the program with it.

mod announcer;
mod chart;
mod history;
mod icons;
mod layout;
mod platform;
mod search;
mod state;
mod theme;
mod timeline;
mod totals;
mod view;

use std::cell::RefCell;
use std::io;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, SystemTime};

use gpui::{
    App, AsyncApp, Bounds, Entity, KeyBinding, Menu, MenuItem, NoAction, QuitMode, TitlebarOptions,
    WeakEntity, WindowBounds, WindowKind, WindowOptions, actions, prelude::*, px, size,
};
use jiff::tz::TimeZone;

use crate::cli::Options;
use crate::monitor::{self, Monitor, Snapshot};
use crate::sessions::SessionHomes;
use crate::sessions::usage::{Usage, UsageReader};
use crate::settings::Settings;
use crate::table::Column;
use state::{ThemeChoice, WindowState};
use view::{MiniView, MonitorView};

const APPLICATION_NAME: &str = "belfry-agents";
/// Upper bound for showing a new snapshot. Looking for one costs next to nothing.
const POLL_TIME: Duration = Duration::from_millis(200);
const START_WIDTH: f32 = 1200.0;
const START_HEIGHT: f32 = 760.0;
const SMALLEST_WIDTH: f32 = 400.0;
const SMALLEST_HEIGHT: f32 = 300.0;
const MINI_WIDTH: f32 = 280.0;
const MINI_HEIGHT: f32 = 176.0;
const MINI_SMALLEST_HEIGHT: f32 = 96.0;
/// Looking at the files of a whole week is only worth it now and then.
const USAGE_REFRESH_TIME: Duration = Duration::from_secs(60);
/// Single letters are shortcuts everywhere except here.
const SEARCH_CONTEXT: &str = "Search";
const KEYS_THAT_TYPE: [&str; 14] = ["k", "j", "r", "g", "t", "/", "f", "a", "d", "z", "m", "e", "c", "o"];

actions!(
    belfry_agents,
    [
        Quit,
        SelectPrevious,
        SelectNext,
        SortPreviousColumn,
        SortNextColumn,
        ReverseOrder,
        ToggleGrouping,
        ChangeTheme,
        FocusNext,
        FocusPrevious,
        FocusSearch,
        LeaveSearch,
        ClearSearch,
        ClearFilters,
        ShowNextStatus,
        ShowNextTool,
        ToggleFolder,
        ChangeTimeRange,
        ToggleDetails,
        ToggleMiniWindow,
        ExportCsv,
        CopyFolder,
        ShowFolder,
        CaretLeft,
        CaretRight,
        CaretToStart,
        CaretToEnd,
        SelectLeft,
        SelectRight,
        SelectToStart,
        SelectToEnd,
        SelectAll,
        DeleteBackwards,
        DeleteForwards,
        Copy,
        Cut,
        Paste
    ]
);

pub fn run(monitor: Monitor, options: &Options, settings: io::Result<Settings>) -> io::Result<()> {
    if !platform::has_display() {
        return Err(io::Error::other("cannot open a window: DISPLAY and WAYLAND_DISPLAY are not set"));
    }
    let snapshots = monitor::watch(monitor, options.interval);
    let usage = watch_usage(SessionHomes::from_environment());
    let mut state = WindowState::new(options.warn_percent, options.interval);
    match settings {
        Ok(settings) => state.settings = settings,
        // After a double click nobody would see the message on standard error.
        Err(error) => state.settings_problem = Some(error.to_string()),
    }
    state.sort_by(Column::Status);
    state.theme = ThemeChoice::Dark;
    let failure = Rc::new(RefCell::new(None));
    let reported_failure = Rc::clone(&failure);
    gpui_platform::application().with_quit_mode(QuitMode::LastWindowClosed).run(move |cx| {
        bind_keys(cx);
        cx.set_app_identity(APPLICATION_NAME, APPLICATION_NAME);
        let view = cx.new(|cx| MonitorView::new(state, cx));
        let weak_view = view.downgrade();
        cx.spawn(async move |cx| receive(&weak_view, &snapshots, &usage, cx).await).detach();
        open_window(view, Some(reported_failure), cx);
    });
    match failure.take() {
        Some(message) => Err(io::Error::other(format!("cannot open a window: {message}"))),
        None => Ok(()),
    }
}

fn bind_keys(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-w", Quit, None),
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("ctrl-w", Quit, None),
        KeyBinding::new("up", SelectPrevious, None),
        KeyBinding::new("k", SelectPrevious, None),
        KeyBinding::new("down", SelectNext, None),
        KeyBinding::new("j", SelectNext, None),
        KeyBinding::new("enter", ToggleDetails, None),
        KeyBinding::new("left", SortPreviousColumn, None),
        KeyBinding::new("right", SortNextColumn, None),
        KeyBinding::new("r", ReverseOrder, None),
        KeyBinding::new("g", ToggleGrouping, None),
        KeyBinding::new("t", ChangeTheme, None),
        KeyBinding::new("f", ShowNextStatus, None),
        KeyBinding::new("a", ShowNextTool, None),
        KeyBinding::new("d", ToggleFolder, None),
        KeyBinding::new("escape", ClearFilters, None),
        KeyBinding::new("z", ChangeTimeRange, None),
        KeyBinding::new("m", ToggleMiniWindow, None),
        KeyBinding::new("e", ExportCsv, None),
        KeyBinding::new("c", CopyFolder, None),
        KeyBinding::new("o", ShowFolder, None),
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
        KeyBinding::new("/", FocusSearch, None),
        KeyBinding::new("cmd-f", FocusSearch, None),
        KeyBinding::new("ctrl-f", FocusSearch, None),
    ]);
    bind_search_keys(cx);
    cx.set_menus([Menu::new(APPLICATION_NAME).items([MenuItem::action("Quit", Quit)])]);
}

fn bind_search_keys(cx: &mut App) {
    let context = Some(SEARCH_CONTEXT);
    cx.bind_keys(KEYS_THAT_TYPE.map(|key| KeyBinding::new(key, NoAction, context)));
    cx.bind_keys([
        KeyBinding::new("enter", LeaveSearch, context),
        KeyBinding::new("escape", ClearSearch, context),
        KeyBinding::new("left", CaretLeft, context),
        KeyBinding::new("right", CaretRight, context),
        KeyBinding::new("home", CaretToStart, context),
        KeyBinding::new("end", CaretToEnd, context),
        KeyBinding::new("cmd-left", CaretToStart, context),
        KeyBinding::new("cmd-right", CaretToEnd, context),
        KeyBinding::new("shift-left", SelectLeft, context),
        KeyBinding::new("shift-right", SelectRight, context),
        KeyBinding::new("shift-home", SelectToStart, context),
        KeyBinding::new("shift-end", SelectToEnd, context),
        KeyBinding::new("backspace", DeleteBackwards, context),
        KeyBinding::new("delete", DeleteForwards, context),
    ]);
    cx.bind_keys(["cmd-a", "ctrl-a"].map(|key| KeyBinding::new(key, SelectAll, context)));
    cx.bind_keys(["cmd-c", "ctrl-c"].map(|key| KeyBinding::new(key, Copy, context)));
    cx.bind_keys(["cmd-x", "ctrl-x"].map(|key| KeyBinding::new(key, Cut, context)));
    cx.bind_keys(["cmd-v", "ctrl-v"].map(|key| KeyBinding::new(key, Paste, context)));
}

/// Reads in the background. The thread ends when nobody receives.
fn watch_usage(homes: SessionHomes) -> Receiver<Usage> {
    let (sender, receiver) = mpsc::sync_channel(1);
    let mut reader = UsageReader::new(homes);
    thread::spawn(move || {
        while sender.send(reader.read(SystemTime::now(), &TimeZone::system())).is_ok() {
            thread::sleep(USAGE_REFRESH_TIME);
        }
    });
    receiver
}

/// Without a place for the failure, a window is open already and the program goes on.
fn open_window(view: Entity<MonitorView>, failure: Option<Rc<RefCell<Option<String>>>>, cx: &mut App) {
    let options = window_options(
        (START_WIDTH, START_HEIGHT),
        (SMALLEST_WIDTH, SMALLEST_HEIGHT),
        WindowKind::Normal,
        cx,
    );
    let opening = cx.open_window(options, {
        let view = view.clone();
        move |window, cx| {
            view.update(cx, |view, cx| view.enter_window(window, cx));
            view
        }
    });
    cx.spawn(async move |cx| match (opening.await, failure) {
        (Ok(window), _) => cx.update(|cx| {
            view.update(cx, |view, _| view.main_window = Some(window));
            cx.activate(true);
        }),
        (Err(error), Some(failure)) => {
            *failure.borrow_mut() = Some(error.to_string());
            cx.update(|cx| cx.quit());
        }
        (Err(error), None) => eprintln!("belfry-agents: cannot open a window: {error}"),
    })
    .detach();
}

/// The small window shows the same state, so both can be open together.
fn open_mini_window(view: Entity<MonitorView>, cx: &mut App) {
    let options = window_options(
        (MINI_WIDTH, MINI_HEIGHT),
        (MINI_WIDTH, MINI_SMALLEST_HEIGHT),
        WindowKind::Floating,
        cx,
    );
    let opening = cx.open_window(options, {
        let view = view.clone();
        move |window, cx| cx.new(|cx| MiniView::new(view, window, cx))
    });
    cx.spawn(async move |cx| match opening.await {
        Ok(window) => cx.update(|cx| view.update(cx, |view, _| view.mini_window = Some(window))),
        Err(error) => eprintln!("belfry-agents: cannot open the small window: {error}"),
    })
    .detach();
}

fn window_options(
    (width, height): (f32, f32),
    (smallest_width, smallest_height): (f32, f32),
    kind: WindowKind,
    cx: &App,
) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(smallest_width), px(smallest_height))),
        titlebar: Some(TitlebarOptions {
            title: Some(APPLICATION_NAME.into()),
            ..TitlebarOptions::default()
        }),
        app_id: Some(APPLICATION_NAME.to_owned()),
        kind,
        ..WindowOptions::default()
    }
}

/// Measuring happens in other threads. This only looks whether something is ready, and never waits.
async fn receive(
    view: &WeakEntity<MonitorView>,
    snapshots: &Receiver<Snapshot>,
    usage: &Receiver<Usage>,
    cx: &mut AsyncApp,
) {
    loop {
        if let Ok(usage) = usage.try_recv() {
            let _ = view.update(cx, |view, cx| view.show_usage(usage, cx));
        }
        let update = match snapshots.try_recv() {
            Ok(snapshot) => view.update(cx, |view, cx| view.show(snapshot, cx)),
            Err(TryRecvError::Empty) => Ok(()),
            Err(TryRecvError::Disconnected) => {
                let _ = view.update(cx, MonitorView::show_that_monitoring_stopped);
                return;
            }
        };
        if update.is_err() {
            return;
        }
        cx.background_executor().timer(POLL_TIME).await;
    }
}
