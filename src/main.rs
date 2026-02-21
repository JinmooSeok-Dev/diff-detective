mod action;
mod app;
mod event;
mod game;
mod puzzle;
mod tui;
mod ui;

use app::App;

fn main() -> std::io::Result<()> {
    let mut terminal = tui::init()?;
    let mut app = App::new();
    let result = app.run(&mut terminal);
    tui::restore()?;
    result
}
