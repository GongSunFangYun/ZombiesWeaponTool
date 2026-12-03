mod app;
mod view;

use self::app::{App, run as run_app};
use crate::engine;
use crossterm::{
    cursor::{Hide, Show},
    execute,
    terminal::{
        EnterAlternateScreen, LeaveAlternateScreen, SetTitle, disable_raw_mode, enable_raw_mode,
    },
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;

const WINDOW_TITLE: &str = concat!("ZombiesWeaponTool v", env!("CARGO_PKG_VERSION"));

fn restore_terminal() {
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
}

pub(crate) fn run() -> io::Result<()> {
    engine::install_exit_guard();
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        engine::release_block_button_now();
        if std::thread::current().name() == Some("main") {
            restore_terminal();
        }
        default_hook(info);
    }));

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, SetTitle(WINDOW_TITLE), EnterAlternateScreen, Hide)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let res = run_app(&mut terminal, &mut app);
    app.release_block();

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, Show)?;

    res
}
