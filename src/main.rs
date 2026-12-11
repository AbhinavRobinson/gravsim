use std::io::{Result};

mod render;
mod ctx;
mod actor;

fn main() -> Result<()> {
    let terminal = ratatui::init();
    let result = render::run (terminal);
    ratatui::restore();
    result
}

