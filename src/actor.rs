use ratatui::{
    Frame,
    style::Color,
    widgets::canvas::{Circle, Context},
};

use crate::render::get_aspect_ratio;

pub struct CircleState {
    pub x: f64,
    pub y: f64,
    pub v_x: f64,
    pub v_y: f64,
    pub size: f64,
}

impl CircleState {
    pub fn draw(&self, ctx: &mut Context<'_>) {
        ctx.draw(&Circle {
            x: self.x,
            y: self.y,
            radius: self.size,
            color: Color::Rgb(25, 200, 75),
        });
    }
    pub fn action(&mut self, frame: &Frame) {
        let (x_range, y_range) = get_aspect_ratio(frame);

        if self.x + self.size < x_range && self.x - self.size > -x_range {
            self.x -= self.v_x;
        } else {
            self.v_x *= -1.0;
            self.x -= self.v_x;
        }
        if self.y + self.size < y_range && self.y - self.size > -y_range {
            self.y -= self.v_y;
        } else {
            self.v_y *= -1.0;
            self.y -= self.v_y;
        }
    }
}
