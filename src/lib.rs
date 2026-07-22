use ratatui::prelude::*;
use ratatui::widgets::Paragraph;

pub struct App { pub readout: String, pub level: u16 }
impl Default for App {
    fn default() -> Self { Self { readout: "No pad pressed".into(), level: 50 } }
}

// BUG: fixed Length cell widths + fixed side-column width, always laid out
// horizontally. When the terminal is small the four fixed-width columns cannot
// fit beside the fixed side column, so cells clip/disappear and the side
// controls are pushed off-screen. No reflow.
pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let outer = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).split(area);
    frame.render_widget(Paragraph::new(app.readout.clone()), outer[0]);

    let cols = Layout::horizontal([Constraint::Min(0), Constraint::Length(16)]).split(outer[1]);
    let (grid_area, side_area) = (cols[0], cols[1]);

    let rows = Layout::vertical([Constraint::Length(1); 4]).split(grid_area);
    for r in 0..4 {
        let cells = Layout::horizontal([Constraint::Length(6); 4]).split(rows[r]);
        for c in 0..4 {
            let n = r * 4 + c + 1;
            frame.render_widget(Paragraph::new(format!("[{n}]")), cells[c]);
        }
    }
    let side = Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).split(side_area);
    frame.render_widget(Paragraph::new(format!("Vol {}", app.level)), side[0]);
    frame.render_widget(Paragraph::new("Clear"), side[1]);
}
