# 🧩 Sudoku Solver (Rust)

A command-line Sudoku solver built in Rust using a classic **backtracking algorithm**.
This project demonstrates recursive problem solving, constraint validation, and efficient grid-based computation.

---

## 🚀 Features

* Solves standard **9×9 Sudoku puzzles**
* Accepts flexible input (`1–9`, `.` or `0` for empty cells)
* Interactive CLI input
* Clean, formatted grid output with separators
* Strong input parsing and validation

---

## 📥 Input Format

Provide Sudoku input as **81 characters**:

* `1–9` → filled cells
* `.` or `0` → empty cells

You can paste input in **single-line or multi-line format**.

### Example Input

```
..3.2.6..
9..3.5..1
..18.64..
..81.29..
7.......8
..67.82..
..26.95..
8..2.3..9
..5.1.3..
```

---

## ▶️ Running the Project

### 🔧 Requirements

* Rust (latest stable)

### 🛠️ Build & Run

```bash
git clone https://github.com/Lokesh-Gopinath/sudoku-solver-rust
cd sudoku-solver-rust
cargo run
```

Then paste your Sudoku puzzle into the terminal.

---

## 🧠 Algorithm Explanation

This solver uses **recursive backtracking**, a brute-force search strategy optimized with constraint checking.

### Steps:

1. Scan the grid to find the next empty cell (`0`)
2. Try placing numbers `1–9`
3. Validate placement using:

   * Row constraint
   * Column constraint
   * 3×3 subgrid constraint
4. Recursively attempt to solve the rest of the grid
5. If a dead end is reached, **backtrack** and try another number

---

## ⏱ Time Complexity

* Worst-case: **O(9ⁿ)**
  (`n` = number of empty cells)

* Practical performance is significantly better due to:

  * Early pruning via constraint checks
  * Reduced search space as the grid fills

---

## ⚙️ Design Decisions

* Used a fixed-size `9×9` array for **predictable performance**
* Separated validation logic (`is_valid`) from solver logic
* Used recursion for clarity and correctness
* Designed CLI input to support flexible user interaction

---

## 🚧 Possible Improvements

* Implement **MRV heuristic (Minimum Remaining Values)** for faster solving
* Use **bitmasking** to optimize constraint checks
* Add **step counter / performance metrics**
* Build a **GUI or web interface**
* Extend to support larger grids (e.g., 16×16 Sudoku)

---

## ✅ Example Output

```
4 8 3 | 9 2 1 | 6 5 7
9 6 7 | 3 4 5 | 8 2 1
2 5 1 | 8 7 6 | 4 9 3
------+-------+------
5 4 8 | 1 3 2 | 9 7 6
7 2 9 | 5 6 4 | 1 3 8
1 3 6 | 7 9 8 | 2 4 5
------+-------+------
3 7 2 | 6 8 9 | 5 1 4
8 1 4 | 2 5 3 | 7 6 9
6 9 5 | 4 1 7 | 3 8 2
```

---

## 📌 What This Project Demonstrates

* Recursive algorithm design
* Backtracking problem solving
* Constraint-based validation
* Clean and modular Rust code structure

---

## 📜 License

This project is open-source and available under the MIT License.
