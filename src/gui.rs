//! The window: opening it, feeding it with snapshots, and closing the program with it.

mod announcer;
mod chart;
#[cfg(windows)]
mod console;
mod display;
mod fonts;
mod history;
mod icons;
mod keys;
mod layout;
mod search;
mod state;
mod theme;
mod timeline;
mod totals;
mod update_bar;
mod view;

use std::fmt::Display;
use std::io::{self, Write};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, SystemTime};

use gpui::{
    App, AsyncApp, Bounds, Entity, KeyBinding, Menu, MenuItem, NoAction, QuitMode, TitlebarOptions,
    WeakEntity, WindowBounds, WindowKind, WindowOptions, actions, point, prelude::*, px, size,
};
use jiff::tz::TimeZone;

use crate::cli::Options;
use crate::monitor::{self, Monitor, Snapshot};
use crate::sessions::SessionHomes;
use crate::sessions::usage::{Usage, UsageReader};
use crate::settings::Settings;
use crate::table::Column;
use keys::MenuEntry;
use state::WindowState;
use view::{MiniView, MonitorView};

const APPLICATION_NAME: &str = "belfry-agents";
/// Upper bound for showing a new snapshot. Looking for one costs next to nothing.
const POLL_TIME: Duration = Duration::from_millis(200);
const START_WIDTH: f32 = 1200.0;
const START_HEIGHT: f32 = 760.0;
const SMALLEST_WIDTH: f32 = 400.0;
const SMALLEST_HEIGHT: f32 = 320.0;
const MINI_WIDTH: f32 = 280.0;
const MINI_HEIGHT: f32 = 220.0;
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
        CloseWindow,
        ToggleMenu,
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
        ToggleDetailsInList,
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
    if !display::is_available() {
        let problem = "cannot open a window: there is no display (DISPLAY and WAYLAND_DISPLAY are not set)";
        return Err(io::Error::other(problem));
    }
    #[cfg(windows)]
    console::close_if_unshared();
    let snapshots = monitor::watch(monitor, options.interval);
    let usage = watch_usage(SessionHomes::from_environment());
    let mut state = WindowState::new(options.warn_percent, options.interval);
    match settings {
        Ok(settings) => state.settings = settings,
        // After a double click nobody would see the message on standard error.
        Err(error) => state.settings_problem = Some(error.to_string()),
    }
    state.sort_by(Column::Status);
    display::application().with_quit_mode(QuitMode::LastWindowClosed).run(move |cx| {
        cx.on_action(|_: &Quit, cx| cx.quit());
        bind_keys(cx);
        set_menus(cx);
        cx.set_app_identity(APPLICATION_NAME, APPLICATION_NAME);
        let connected = display::connect(cx);
        cx.spawn(async move |cx| {
            if let Err(error) = connected.await {
                fail(&error);
            }
            let view = cx.update(|cx| {
                let view = cx.new(|cx| MonitorView::new(state, cx));
                open_window(view.clone(), WindowFailure::EndsTheProgram, cx);
                view.downgrade()
            });
            receive(&view, &snapshots, &usage, cx).await;
        })
        .detach();
    });
    Ok(())
}

/// Ends the program at once, because on macOS quitting the application would report success.
fn fail(error: &impl Display) -> ! {
    let _ = writeln!(io::stderr(), "belfry-agents: cannot open a window: {error:#}");
    std::process::exit(1)
}

/// The menu bar of macOS. The window has the same commands in its own menu.
fn set_menus(cx: &mut App) {
    let item = |entry: MenuEntry| MenuItem::Action {
        name: entry.label.into(),
        action: entry.action,
        os_action: None,
        checked: false,
        disabled: false,
    };
    let close = MenuItem::action("Close window", CloseWindow);
    cx.set_menus([
        Menu::new(APPLICATION_NAME).items(
            keys::update_menu().into_iter().map(item).chain([MenuItem::action("Quit belfry-agents", Quit)]),
        ),
        Menu::new("File").items(keys::file_menu().into_iter().map(item).chain([close])),
        Menu::new("View").items(keys::view_menu().into_iter().map(item)),
    ]);
}

fn bind_keys(cx: &mut App) {
    // First, because the menu bar shows the first keys of every command.
    cx.bind_keys(keys::shortcuts());
    cx.bind_keys([
        KeyBinding::new("up", SelectPrevious, None),
        KeyBinding::new("k", SelectPrevious, None),
        KeyBinding::new("down", SelectNext, None),
        KeyBinding::new("j", SelectNext, None),
        KeyBinding::new("enter", ToggleDetailsInList, None),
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
    ]);
    bind_search_keys(cx);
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

/// What it means when a window cannot be opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WindowFailure {
    EndsTheProgram,
    /// Another window is open already.
    IsReported,
}

fn open_window(view: Entity<MonitorView>, failure: WindowFailure, cx: &mut App) {
    let mut options = window_options(
        (START_WIDTH, START_HEIGHT),
        (SMALLEST_WIDTH, SMALLEST_HEIGHT),
        WindowKind::Normal,
        cx,
    );
    if let Some(titlebar) = &mut options.titlebar {
        titlebar.traffic_light_position = Some(point(px(13.0), px(13.0)));
    }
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
        (Err(error), WindowFailure::EndsTheProgram) => fail(&error),
        (Err(error), WindowFailure::IsReported) => {
            eprintln!("belfry-agents: cannot open a window: {error}");
        }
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
            // On macOS the content reaches up to the window buttons, in the chosen colours.
            appears_transparent: cfg!(target_os = "macos"),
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
