use std::io;

const SIZE: usize = 9;

fn print_grid(grid: &[[u8; SIZE]; SIZE]) {
    for (i, row) in grid.iter().enumerate() {
        for (j, &num) in row.iter().enumerate() {
            print!("{} ", num);
            if (j + 1) % 3 == 0 && j < SIZE - 1 {
                print!("| ");
            }
        }
        println!();
        if (i + 1) % 3 == 0 && i < SIZE - 1 {
            println!("------+-------+------");
        }
    }
}

fn is_valid(grid: &[[u8; SIZE]; SIZE], row: usize, col: usize, num: u8) -> bool {
    for x in 0..SIZE {
        if grid[row][x] == num || grid[x][col] == num {
            return false;
        }
    }
    let start_row = row - row % 3;
    let start_col = col - col % 3;
    for r in 0..3 {
        for c in 0..3 {
            if grid[start_row + r][start_col + c] == num {
                return false;
            }
        }
    }
    true
}

fn solve_sudoku(grid: &mut [[u8; SIZE]; SIZE]) -> bool {
    for row in 0..SIZE {
        for col in 0..SIZE {
            if grid[row][col] == 0 {
                for num in 1..=9 {
                    if is_valid(grid, row, col, num) {
                        grid[row][col] = num;
                        if solve_sudoku(grid) {
                            return true;
                        }
                        grid[row][col] = 0;
                    }
                }
                return false;
            }
        }
    }
    true
}

fn main() {
    loop {
        println!("\nPaste Sudoku (digits for numbers, '.' or '0' for blanks).");
        println!("Type 'exit' to quit:");

        let mut raw_input = String::new();
        io::stdin().read_line(&mut raw_input).unwrap();

        if raw_input.trim().eq_ignore_ascii_case("exit") {
            println!("Goodbye!");
            break;
        }

        let mut nums: Vec<u8> = Vec::new();

        // Process pasted text, char by char
        for ch in raw_input.chars() {
            match ch {
                '1'..='9' => nums.push(ch.to_digit(10).unwrap() as u8),
                '0' | '.' => nums.push(0),
                _ => {} // ignore spaces, newlines, etc.
            }
        }

        // Keep reading until we have all 81 numbers
        while nums.len() < SIZE * SIZE {
            let mut more_input = String::new();
            io::stdin().read_line(&mut more_input).unwrap();
            for ch in more_input.chars() {
                match ch {
                    '1'..='9' => nums.push(ch.to_digit(10).unwrap() as u8),
                    '0' | '.' => nums.push(0),
                    _ => {}
                }
            }
        }

        if nums.len() != SIZE * SIZE {
            println!("❌ Invalid input: Expected 81 cells, got {}", nums.len());
            continue;
        }

        let mut grid = [[0u8; SIZE]; SIZE];
        for i in 0..SIZE {
            for j in 0..SIZE {
                grid[i][j] = nums[i * SIZE + j];
            }
        }

        if solve_sudoku(&mut grid) {
            println!("\nSolved Sudoku:");
            print_grid(&grid);
        } else {
            println!("No solution exists.");
        }
    }
}
