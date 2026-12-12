use std::{io::Result, time::Duration};

use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    DefaultTerminal, Frame,
    style::Color,
    widgets::{Block, canvas::Canvas},
};

use crate::{actor::CircleState, ctx};

pub fn get_aspect_ratio(frame: &Frame) -> (f64, f64) {
    let area = frame.area();
    let aspect_ratio = area.width as f64 / (area.height as f64 * 2.0);
    let y_range = 100.0;
    let x_range = y_range * aspect_ratio;

    (x_range, y_range)
}

pub fn run(mut terminal: DefaultTerminal) -> Result<()> {
    let mut stateful_circle = CircleState {
        x: 0.0,
        y: 0.0,
        v_x: 2.0,
        v_y: 2.0,
        size: 2.0,
    };

    loop {
        terminal.draw(|frame| render(frame, &mut stateful_circle))?;
        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    break Ok(());
                }
            }
        }
    }
}

pub fn render(frame: &mut Frame, stateful_circle: &mut CircleState) {
    let area = frame.area();
    let (x_range, y_range) = get_aspect_ratio(frame);

    stateful_circle.action(frame);

    let canvas = Canvas::default()
        .block(Block::bordered().title("DVD!"))
        .background_color(Color::Rgb(0, 15, 0))
        .marker(ratatui::symbols::Marker::Sextant)
        .x_bounds([-x_range, x_range])
        .y_bounds([-y_range, y_range])
        .paint(|c| {
            ctx::draw(c, stateful_circle);
        });

    frame.render_widget(canvas, area);
}
