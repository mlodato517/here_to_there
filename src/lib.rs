// TODOs:
//
// 1) Draw Triangles
// 2) draw_line() not just from origin
// 3) draw_line() Handle infinite slope
// 4) draw_line() Handle negative slope
// 5) Figure out quickcheck
// 6) Other canvas, like curses
// 7) Optimize draw_line()
// 8) 3D Graphics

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

pub fn draw_line<C: Canvas>(canvas: &mut C, point1: Point) {
    let x0 = 0;
    let y0 = 0;

    let slope = point1.y as f64 / point1.x as f64;
    let b = 0.0;

    if slope <= 1.0 {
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
        draw_line(&mut canvas, Point { x: 3, y: 1 });

        assert_eq!(expected.as_slice(), canvas.points);
    }

    #[test]
    fn symmetry_with_the_last_one_because_we_only_have_ten_minutes_left() {
        let mut canvas = BufferCanvas::default();
        let expected = [(0, 0), (0, 1), (1, 2), (1, 3)].map(Point::from);
        draw_line(&mut canvas, Point { x: 1, y: 3 });

        assert_eq!(expected.as_slice(), canvas.points);
    }

    #[test]
    fn horizontal_line() {
        let mut canvas = BufferCanvas::default();
        let expected = [(0, 0), (1, 0), (2, 0), (3, 0)].map(Point::from);
        draw_line(&mut canvas, Point { x: 3, y: 0 });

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
