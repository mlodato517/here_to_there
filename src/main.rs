//! Bill Gates Rulez

use here_to_there::{Canvas, Point, StdOutCanvas};

fn main() {
    draw_line((0, 1), (1, 2), '1');
    draw_line((0, 1), (2, 1), '2');
    draw_line((0, 1), (1, 1), '3');
    draw_line((0, 1), (1, 3), '4');
    draw_line((0, 1), (3, 1), '5');

    draw_line((1, 1), (2, 2), '6');

    draw_line((2, 2), (1, 1), '7');
}

fn draw_line(point0: impl Into<Point>, point1: impl Into<Point>, display_char: char) {
    let mut canvas = StdOutCanvas::new(display_char);
    here_to_there::draw_line(&mut canvas, point0.into(), point1.into());
    canvas.flush();
}
