use std::env;
use std::fs::read_to_string;
use std::fs::File;
use std::io::BufReader;

fn read_to_2d_array(filename: &str) -> Vec<Vec<char>> {
    read_to_string(filename)
        .unwrap_or_default()
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let input_file_path = &args[1];
    let problem_part = &args[2];

    let grid = read_to_2d_array(&input_file_path);
    // Print the grid to verify
    for row in &grid {
        for &cell in row {
            print!("{}", cell);
        }
        println!();
    }

    if problem_part == "1" {
    } else if problem_part == "2" {
    }
}

fn check_top_left() -> bool {
    return false;
}

fn check_top_right() -> bool {
    return false;
}

fn check_bottom_left() -> bool {
    return false;
}

fn check_bottom_right() -> bool {
    return false;
}

fn check_right() -> bool {
    return false;
}

fn check_left() -> bool {
    return false;
}

fn check_down() -> bool {
    return false;
}

fn check_up() -> bool {
    return false;
}