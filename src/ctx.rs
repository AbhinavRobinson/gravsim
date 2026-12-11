use ratatui::widgets::canvas::Context;

use crate::actor::CircleState;

pub fn draw(ctx: &mut Context<'_>, stateful_circle: &CircleState) {
    stateful_circle.draw(ctx);
}
