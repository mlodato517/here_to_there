//! Bill Gates Rulez

fn main() {
    draw_line(1, 2, '█');
    draw_line(2, 1, '#');
    draw_line(1, 1, '#');
    draw_line(1, 3, '#');
    draw_line(3, 1, '█');
}

fn draw_line(x: u64, y: u64, display_char: char) {
    let pixels = here_to_there::pixels(x, y);

    let mut current_row = 0;
    let mut current_col = 0;
    for (x, y) in pixels {
        if y != current_row {
            println!();
            current_row = y;
            current_col = 0;
        }
        for _ in 0..(x - current_col) {
            print!(" ");
        }
        current_col = x + 1;
        print!("{display_char}");
    }
    println!();
}
