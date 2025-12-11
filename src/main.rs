// Import the standard input/output module for reading user input
use std::io;

// Define the size of the Sudoku grid (9x9)
const SIZE: usize = 9;

/// Prints the current state of the Sudoku grid with formatting:
/// - Spaces between numbers
/// - Vertical dividers (`|`) after every 3 columns
/// - Horizontal dividers (`------+-------+------`) after every 3 rows
fn print_grid(grid: &[[u8; SIZE]; SIZE]) {  
    for (i, row) in grid.iter().enumerate() {
        for (j, &num) in row.iter().enumerate() {
            // Print the number (0 will appear as 0; you could replace with '.' if desired)
            print!("{} ", num);
            // Add vertical separator after columns 2 and 5 (0-based index)
            if (j + 1) % 3 == 0 && j < SIZE - 1 {
                print!("| ");
            }
        }
        println!(); // New line after each row
        // Add horizontal separator after rows 2 and 5
        if (i + 1) % 3 == 0 && i < SIZE - 1 {
            println!("------+-------+------");
        }
    }
}

/// Checks whether placing `num` at position `(row, col)` is valid according to Sudoku rules:
/// - No duplicate in the same row
/// - No duplicate in the same column
/// - No duplicate in the 3x3 subgrid
fn is_valid(grid: &[[u8; SIZE]; SIZE], row: usize, col: usize, num: u8) -> bool {
    // Check row and column for duplicates
    for x in 0..SIZE {
        if grid[row][x] == num || grid[x][col] == num {
            return false;
        }
    }

    // Determine the top-left corner of the 3x3 subgrid containing (row, col)
    let start_row = row - row % 3;
    let start_col = col - col % 3;

    // Check the 3x3 subgrid for duplicates
    for r in 0..3 {
        for c in 0..3 {
            if grid[start_row + r][start_col + c] == num {
                return false;
            }
        }
    }

    // If no conflicts found, the placement is valid
    true
}

/// Solves the Sudoku puzzle using backtracking recursion:
/// - Finds the next empty cell (value 0)
/// - Tries numbers 1–9 in that cell
/// - Recursively attempts to solve the rest of the grid
/// - Backtracks if a number leads to an invalid state
fn solve_sudoku(grid: &mut [[u8; SIZE]; SIZE]) -> bool {
    // Iterate through every cell in the grid
    for row in 0..SIZE {
        for col in 0..SIZE {
            // If the cell is empty (0), try to fill it
            if grid[row][col] == 0 {
                // Try digits 1 through 9
                for num in 1..=9 {
                    if is_valid(grid, row, col, num) {
                        // Place the number tentatively
                        grid[row][col] = num;
                        // Recurse to solve the rest of the puzzle
                        if solve_sudoku(grid) {
                            return true; // Solution found!
                        }
                        // Backtrack: reset the cell if this path fails
                        grid[row][col] = 0;
                    }
                }
                // No valid number works—this branch is unsolvable
                return false;
            }
        }
    }
    // All cells filled → puzzle solved
    true
}

/// Main function: runs an interactive loop where the user can input Sudoku puzzles.
/// Accepts input as a string of 81 characters (digits 1–9, plus '.' or '0' for blanks).
/// Supports multi-line input until 81 cells are received.
fn main() {
    loop {
        println!("\nPaste Sudoku (digits for numbers, '.' or '0' for blanks).");
        println!("Type 'exit' to quit:");

        let mut raw_input = String::new();
        io::stdin().read_line(&mut raw_input).unwrap();

        // Allow user to quit gracefully
        if raw_input.trim().eq_ignore_ascii_case("exit") {
            println!("Goodbye!");
            break;
        }

        let mut nums: Vec<u8> = Vec::new();

        // Parse the first line: extract digits and blanks ('.' or '0')
        for ch in raw_input.chars() {
            match ch {
                '1'..='9' => nums.push(ch.to_digit(10).unwrap() as u8),
                '0' | '.' => nums.push(0), // Represent empty cells as 0
                _ => {} // Ignore whitespace, newlines, etc.
            }
        }

        // If fewer than 81 cells, keep reading lines until we have enough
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

        // Validate that we now have exactly 81 cells
        if nums.len() != SIZE * SIZE {
            println!("❌ Invalid input: Expected 81 cells, got {}", nums.len());
            continue;
        }

        // Convert the flat list into a 9x9 grid
        let mut grid = [[0u8; SIZE]; SIZE];
        for i in 0..SIZE {
            for j in 0..SIZE {
                grid[i][j] = nums[i * SIZE + j];
            }
        }

        // Attempt to solve the puzzle
        if solve_sudoku(&mut grid) {
            println!("\nSolved Sudoku:");
            print_grid(&grid);
        } else {
            println!("No solution exists.");
        }
    }
}
