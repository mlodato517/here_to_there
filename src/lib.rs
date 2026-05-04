pub trait Canvas {
    fn write_pixel();
    fn flush();
}

// TODO Iterator?
pub fn pixels(x1: u64, y1: u64) -> Vec<(u64, u64)> {
    // TODO Don't assume drawing from origin
    let x0 = 0;
    let y0 = 0;

    // TODO Handle infinite slope
    // TODO Handle negative slope
    let slope = y1 as f64 / x1 as f64;
    let b = 0.0;

    if slope <= 1.0 {
        // Drawing a more horizontal line. Test intersection with vertical lines.
        // y = mx + b
        // This is essentially setting the x value and calculating the y value.
        //
        // We add 0.5 and cast instead of rounding because we feel like it.
        (x0..=x1)
            .map(|x| (x, (slope * x as f64 + b + 0.5) as u64))
            .collect()
    } else {
        // Drawing a more vertical line. Test intersection with horizontal lines.
        // x = (y - b) / m
        // This is essentially setting the y value and calculating the x value.
        (y0..=y1)
            .map(|y| ((((y as f64 - b) / slope) + 0.5) as u64, y))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_one_thing_chris_came_up_with_on_that_call() {
        let expected = &[(0, 0), (1, 0), (2, 1), (3, 1)][..];
        let actual = pixels(3, 1);

        assert_eq!(expected, actual);
    }

    #[test]
    fn symmetry_with_the_last_one_because_we_only_have_ten_minutes_left() {
        let expected = &[(0, 0), (0, 1), (1, 2), (1, 3)][..];
        let actual = pixels(1, 3);

        assert_eq!(expected, actual);
    }

    #[test]
    fn horizontal_line() {
        let expected = &[(0, 0), (1, 0), (2, 0), (3, 0)][..];
        let actual = pixels(3, 0);

        assert_eq!(expected, actual)
    }

    // TODO Make this work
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
