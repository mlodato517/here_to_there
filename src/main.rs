//! Bill Gates Rulez

use here_to_there::{Canvas, Point, StdOutCanvas};

fn main() {
    draw_line(1, 2, '█');
    draw_line(2, 1, '#');
    draw_line(1, 1, '#');
    draw_line(1, 3, '#');
    draw_line(3, 1, '█');
}

fn draw_line(x: u64, y: u64, display_char: char) {
    let mut canvas = StdOutCanvas::new(display_char);
    here_to_there::draw_line(&mut canvas, Point { x, y });
    canvas.flush();
}
