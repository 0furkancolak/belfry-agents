//! The window: opening it, feeding it with snapshots, and closing the program with it.

mod chart;
mod history;
mod platform;
mod sort;
mod state;
mod theme;
mod view;

use std::cell::RefCell;
use std::io;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use gpui::{
    App, AsyncApp, Bounds, KeyBinding, Menu, MenuItem, QuitMode, TitlebarOptions, WeakEntity, WindowBounds,
    WindowOptions, actions, prelude::*, px, size,
};

use crate::cli::Options;
use crate::monitor::{self, Monitor, Snapshot};
use state::WindowState;
use view::MonitorView;

const APPLICATION_NAME: &str = "belfry-agents";
/// Upper bound for showing a new snapshot. Looking for one costs next to nothing.
const POLL_TIME: Duration = Duration::from_millis(200);
const START_WIDTH: f32 = 1120.0;
const START_HEIGHT: f32 = 680.0;
const SMALLEST_WIDTH: f32 = 340.0;
const SMALLEST_HEIGHT: f32 = 240.0;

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
        FocusPrevious
    ]
);

pub fn run(monitor: Monitor, options: &Options) -> io::Result<()> {
    if !platform::has_display() {
        return Err(io::Error::other("cannot open a window: DISPLAY and WAYLAND_DISPLAY are not set"));
    }
    let snapshots = monitor::watch(monitor, options.interval);
    let state = WindowState::new(options.warn_percent, options.interval);
    let failure = Rc::new(RefCell::new(None));
    let reported_failure = Rc::clone(&failure);
    gpui_platform::application().with_quit_mode(QuitMode::LastWindowClosed).run(move |cx| {
        bind_keys(cx);
        open_window(state, snapshots, reported_failure, cx);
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
        KeyBinding::new("left", SortPreviousColumn, None),
        KeyBinding::new("right", SortNextColumn, None),
        KeyBinding::new("r", ReverseOrder, None),
        KeyBinding::new("g", ToggleGrouping, None),
        KeyBinding::new("t", ChangeTheme, None),
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
    ]);
    cx.set_menus([Menu::new(APPLICATION_NAME).items([MenuItem::action("Quit", Quit)])]);
}

fn open_window(
    state: WindowState,
    snapshots: Receiver<Snapshot>,
    failure: Rc<RefCell<Option<String>>>,
    cx: &mut App,
) {
    let bounds = Bounds::centered(None, size(px(START_WIDTH), px(START_HEIGHT)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(SMALLEST_WIDTH), px(SMALLEST_HEIGHT))),
        titlebar: Some(TitlebarOptions {
            title: Some(APPLICATION_NAME.into()),
            ..TitlebarOptions::default()
        }),
        app_id: Some(APPLICATION_NAME.to_owned()),
        ..WindowOptions::default()
    };
    let opening = cx.open_window(options, move |window, cx| {
        let view = cx.new(|cx| MonitorView::new(state, window, cx));
        let receiving_view = view.downgrade();
        cx.spawn(async move |cx| receive_snapshots(&receiving_view, &snapshots, cx).await).detach();
        view
    });
    cx.spawn(async move |cx| match opening.await {
        Ok(_) => cx.update(|cx| cx.activate(true)),
        Err(error) => {
            *failure.borrow_mut() = Some(error.to_string());
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
}

/// Snapshots are taken in another thread. This only looks whether one is ready, and never waits for it.
async fn receive_snapshots(
    view: &WeakEntity<MonitorView>,
    snapshots: &Receiver<Snapshot>,
    cx: &mut AsyncApp,
) {
    loop {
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
