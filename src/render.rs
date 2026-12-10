use std::{io::Result, time::Duration};

use crossterm::event::{self, Event, KeyCode};
use ratatui::{DefaultTerminal, Frame, style::Color, widgets::{Block, canvas::{Canvas, Circle}}};

use crate::ctx;

pub fn run(mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        terminal.draw(render)?;
        if event::poll(Duration::from_millis(16))? {
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') {
                break Ok(());
            }
        }
    }
    }
}

pub fn render(frame: &mut Frame) {
    let area = frame.area();
    let aspect_ratio = area.width as f64 / (area.height as f64 * 2.0);
    
    let y_range = 100.0;
    let x_range = y_range * aspect_ratio;

    let canvas = Canvas::default()
        .block(Block::bordered().title("Like a Radar!"))
        .background_color(Color::Rgb(0, 15, 0))
        .marker(ratatui::symbols::Marker::Braille)
        .x_bounds([-x_range, x_range])
        .y_bounds([-y_range, y_range])
        .paint(|c| {
           ctx::draw(c);
        });

    frame.render_widget(canvas, area);
}
