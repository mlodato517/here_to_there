pub fn pixels(x1: u64, y1: u64) -> Vec<(u64, u64)> {
    let x0 = 0;
    let _y0 = 0;

    // Assume x1 != 0...
    let slope = y1 as f64 / x1 as f64;

    (x0..=x1)
        .map(|x| (x, (slope * x as f64 + 0.5) as u64))
        .collect()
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
}
