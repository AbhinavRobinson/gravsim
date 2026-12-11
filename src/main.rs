use std::io::Result;

mod actor;
mod ctx;
mod render;

fn main() -> Result<()> {
    let terminal = ratatui::init();
    let result = render::run(terminal);
    ratatui::restore();
    result
}
