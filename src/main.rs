use std::io::stdout;
use ratatui::{Terminal, backend::CrosstermBackend};
use control_grid::{render, App};
fn main() -> std::io::Result<()> {
    let mut t = Terminal::new(CrosstermBackend::new(stdout()))?;
    let app = App::default();
    t.draw(|f| render(f, &app))?;
    Ok(())
}
