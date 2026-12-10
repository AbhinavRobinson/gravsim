use ratatui::{style::Color::{self, Green}, widgets::canvas::{Circle, Context, Points}};

use std::sync::LazyLock;
use std::time::Instant;

static START: LazyLock<Instant> = LazyLock::new(Instant::now);

pub fn draw(ctx: &mut Context<'_>) {
    let size = 64;
    let radius = size as f64;
    let speed = -4.0;
    let angle = START.elapsed().as_secs_f64() * speed;
    let (sin, cos) = angle.sin_cos();

    ctx.draw(&Circle{
        x: 0.0,
        y: 0.0,
        radius: radius,
        color: Color::Rgb(0, 100, 0),
    });

    for i in 0..size {
        for j in 0..i {
            let x = i as f64;
            let y = j as f64;
            if x*x + y*y <= radius*radius {
                let rx = x * cos - y * sin;
                let ry = x * sin + y * cos;

                ctx.draw(&Points{
                        coords:&[(rx, ry)],
                        color: Green
                })
            }
        }
    }
}
