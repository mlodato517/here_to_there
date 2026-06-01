// TODOs:
//
// 1) draw_line() Handle infinite slope
// 2) draw_line() Handle horizontal-ish and vertical-ish positive and negative slopes
// 3) Draw Triangles
// 4) Figure out quickcheck
// 5) Other canvas, like curses
// 6) Optimize draw_line()
// 7) 3D Graphics
// 8) Evaluate draw_line() order for ergonomics/perf

#[derive(Debug, PartialEq)]
pub struct Point {
    pub x: u64,
    pub y: u64,
}

impl From<(u64, u64)> for Point {
    fn from((x, y): (u64, u64)) -> Self {
        Self { x, y }
    }
}

pub trait Canvas {
    fn write_pixel(&mut self, point: Point);
    fn flush(&mut self);
}

pub struct StdOutCanvas {
    display_char: char,
    points: Vec<Point>,
}

impl StdOutCanvas {
    pub fn new(display_char: char) -> Self {
        Self {
            display_char,
            points: Default::default(),
        }
    }
}

impl Canvas for StdOutCanvas {
    fn write_pixel(&mut self, point: Point) {
        self.points.push(point);
    }

    fn flush(&mut self) {
        let mut current_row = 0;
        let mut current_col = 0;
        for point in std::mem::take(&mut self.points) {
            let Point { x, y } = point;
            if y != current_row {
                println!();
                current_row = y;
                current_col = 0;
            }
            for _ in 0..(x - current_col) {
                print!(" ");
            }
            current_col = x + 1;
            print!("{}", self.display_char);
        }
        println!();
    }
}

pub fn draw_line<C: Canvas>(canvas: &mut C, point0: Point, point1: Point) {
    let Point { x: x0, y: y0 } = point0;
    let Point { x: x1, y: y1 } = point1;

    let slope = (y1 - y0) as f64 / (x1 - x0) as f64;
    let b = y0 as f64 - x0 as f64 * slope;

    if slope <= 1.0 {
        todo!("If we're drawing a horizontal line, we prefer drawing left-to-right.");

        // Drawing a more horizontal line. Test intersection with vertical lines.
        // y = mx + b
        // This is essentially setting the x value and calculating the y value.
        //
        // We add 0.5 and cast instead of rounding because we feel like it.
        for x in x0..=point1.x {
            let y = (slope * x as f64 + b + 0.5) as u64;
            let point = Point { x, y };
            canvas.write_pixel(point);
        }
    } else {
        todo!("If we're drawing a vertical line, we prefer drawing top-to-bottom.");

        // Drawing a more vertical line. Test intersection with horizontal lines.
        // x = (y - b) / m
        // This is essentially setting the y value and calculating the x value.
        for y in y0..=point1.y {
            let x = (((y as f64 - b) / slope) + 0.5) as u64;
            let point = Point { x, y };
            canvas.write_pixel(point);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct BufferCanvas {
        points: Vec<Point>,
    }
    impl Canvas for BufferCanvas {
        fn write_pixel(&mut self, point: Point) {
            self.points.push(point);
        }

        fn flush(&mut self) {}
    }

    #[test]
    fn handles_one_thing_chris_came_up_with_on_that_call() {
        let mut canvas = BufferCanvas::default();
        let expected = [(0, 0), (1, 0), (2, 1), (3, 1)].map(Point::from);
        draw_line(&mut canvas, Point { x: 0, y: 0 }, Point { x: 3, y: 1 });

        assert_eq!(expected.as_slice(), canvas.points);
    }

    #[test]
    fn symmetry_with_the_last_one_because_we_only_have_ten_minutes_left() {
        let mut canvas = BufferCanvas::default();
        let expected = [(0, 0), (0, 1), (1, 2), (1, 3)].map(Point::from);
        draw_line(&mut canvas, Point { x: 0, y: 0 }, Point { x: 1, y: 3 });

        assert_eq!(expected.as_slice(), canvas.points);
    }

    #[test]
    fn horizontal_line() {
        let mut canvas = BufferCanvas::default();
        let expected = [(0, 0), (1, 0), (2, 0), (3, 0)].map(Point::from);
        draw_line(&mut canvas, Point { x: 0, y: 0 }, Point { x: 3, y: 0 });

        assert_eq!(expected.as_slice(), canvas.points)
    }

    #[test]
    fn correctly_draws_horizontal_line_from_not_origin() {
        let mut canvas = BufferCanvas::default();
        let expected = [(1, 2), (2, 2), (3, 2)].map(Point::from);
        draw_line(&mut canvas, Point { x: 1, y: 2 }, Point { x: 3, y: 2 });

        assert_eq!(expected.as_slice(), canvas.points)
    }

    // quickcheck! {
    //     fn symmetry(x: u8, y: u8) -> bool {
    //         if  x == 0 {
    //             return true;
    //         }

    //         let x = x as u64;
    //         let y = y as u64;

    //         let one = pixels(x, y);
    //         let two = pixels(y, x);

    //         let one_flipped = one.into_iter().map(|(x, y)| (y, x)).collect::<Vec<_>>();
    //         one_flipped == two
    //     }
    // }
}
