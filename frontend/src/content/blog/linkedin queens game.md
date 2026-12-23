---
title: 'LinkedIn Queens Game Auto Solve'
description: 'Building a Rust backtracking solver and browser bot for LinkedIn Queens, plus contributing a Show Solution feature to an open-source clone.'
pubDate: 'Jun 8 2025'
heroImage: '../../assets/linkedin_queens.jpg'
---

LinkedIn's daily **Queens** puzzle is one of the few genuinely fun parts of LinkedIn—and like any daily game with streaks, it's easy to get hooked. I wanted to see if I could automate it end-to-end in **Rust**: open the browser, read the board, solve it, and place the queens so I could rank at the top of the daily leaderboard.

## Demo

Here is `cargo r --release` solving LinkedIn Queens #403 (Hard) in **2 seconds** (compared to that day's 3:08 average):

![LinkedIn Queens browser automation solving](/LinkedIn_queens_demo.gif)

Source code: [abd0-omar/linkedin_queens](https://github.com/abd0-omar/linkedin_queens)

## The Rules (vs. Classic N-Queens)

If you've solved LeetCode's N-Queens problem, LinkedIn Queens is close with two twists. On an N×N board split into N colored regions, you need to place N queens so that:

- Every **row** and **column** has exactly one queen.
- Every **colored region** has exactly one queen.
- No two queens **touch diagonally**—only immediate 1-step diagonal neighbors are forbidden, not full chessboard diagonals.

## Solving the Board in Rust

Because every row gets exactly one queen, a row-by-row backtracking solver is more than fast enough for LinkedIn's board sizes.

For each cell `(row, col)`, `is_valid` checks three things:
1. No queen already sits in `col` in an earlier row.
2. Neither upper-diagonal neighbor—`(row - 1, col - 1)` or `(row - 1, col + 1)`—holds a queen.
3. No queen has been placed in this cell's color region yet.

At first, I checked the color region with an 8-directional DFS across the board. Then I realized that on official LinkedIn puzzles each color forms a single region, so a `HashSet<CellColor>` replaces the entire DFS with an O(1) lookup:

```rust
fn is_valid(
    board: &Vec<Vec<CellColor>>,
    status: &mut Vec<Vec<Option<Status>>>,
    row: usize,
    col: usize,
    n: usize,
    colors: &HashSet<CellColor>,
) -> bool {
    // Check previous rows in the same column
    for r in 0..row {
        if status[r][col].is_some() {
            return false;
        }
    }

    // Check immediate upper-left and upper-right diagonals
    for (nr, nc) in [
        (row.wrapping_sub(1), col.wrapping_sub(1)),
        (row.wrapping_sub(1), col + 1),
    ] {
        if (0..n).contains(&nr) && (0..n).contains(&nc) {
            if status[nr][nc].is_some() {
                return false;
            }
        }
    }

    if colors.contains(&board[row][col]) {
        return false;
    }
    true
}
```

Once `row == n`, each queen's `(row, col)` is flattened into `row * n + col` to match LinkedIn's `data-cell-idx` attribute on the DOM cells.

## Reading the Board

Getting the board layout into Rust went through two iterations.

### Attempt 1: Image Processing

My first version (`image_processor.rs`, using the `image` crate) worked from a cropped screenshot of the puzzle:
- Scanned for black grid lines with a sliding window to detect board and cell dimensions.
- Sampled each cell off-center (1/4 from the left, 3/4 from the top) so it still read the right color even if a queen icon was sitting in the middle of the cell.
- Matched the sampled RGB pixel against LinkedIn's 10 board colors using Manhattan distance.

It worked, but relying on screenshots meant fragile cropping and color thresholds.

### Attempt 2: Scraping the DOM

Inspecting the page revealed something much cleaner (`html_parser.rs`, using `scraper`):
- `div#queens-grid` already exposes `--rows` and `--cols` in its `style` attribute.
- Every `div.queens-cell-with-border` has an `aria-label` containing the exact row, column, and color name (like `"Peach Orange"` or `"Lavender"`).

```rust
let cell_selector = Selector::parse("div.queens-cell-with-border").unwrap();

for cell in document.select(&cell_selector) {
    let label = cell.value().attr("aria-label").unwrap();
    let row = label
        .split("row ")
        .nth(1)
        .and_then(|s| s.split(",").next())
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap()
        - 1;
    let col = label
        .split("column ")
        .nth(1)
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap()
        - 1;

    board[row][col] = CellColor::from_aria_label(label).unwrap();
}
```

No pixel math, no cropping—just direct HTML parsing.

## Automating the Browser

To wire the solver up to the live game, I used [`thirtyfour`](https://crates.io/crates/thirtyfour) (Rust's WebDriver client) with `msedgedriver` and `tokio`:

1. **Stay logged in:** Launch Edge with a dedicated `--user-data-dir` profile so the LinkedIn session persists across runs.
2. **Start fast:** Open the Queens page, poll for `#launch-footer-start-button` (dismissing any intro modal if present), and grab `#queens-grid`'s HTML as soon as the cells mount.
3. **Click the solution:** Find each solved index via `[data-cell-idx="..."]` and click it twice—the first click marks an `X`, and the second places the queen.

```rust
for &idx in solution_indices {
    let cell = grid
        .find(By::Css(format!("[data-cell-idx=\"{}\"]", idx).as_str()))
        .await?;

    // First click places an X, second click places a Queen
    cell.click().await?;
    cell.click().await?;
}
```

## Contributing a "Show Solution" Button

After building the Rust bot, I came across [`samimsu/queens-game`](https://github.com/samimsu/queens-game)—an open-source web clone archiving past LinkedIn Queens levels—and opened a PR to add a **Show Solution** button to the UI.

![LinkedIn Queens Contribution](../../assets/linkedin_queens_contribution_demo.gif)

Contribution PR: [samimsu/queens-game#678](https://github.com/samimsu/queens-game/pull/678)

I ported the backtracking solver to TypeScript and built a `ToggleSolutionButton` React component with a few details to keep the UX clean:
- **Toggle & restore:** Snapshots your in-progress board in a `useRef` before showing the solution, then restores it when you click **Hide Solution**.
- **Solution caching:** Solves the level once and caches the result so toggling is instant.
- **State protection:** Disables board clicks, Undo, and Reset (and dims the grid with `opacity-75`) while the solution is visible so you can't corrupt your game state.
- **Multiple solutions:** Supports stepping through solutions (`← Previous` / `Next →`) when a level has more than one valid answer.

### Why Community Levels Were Skipped

I intentionally excluded community-made levels from the button because of two edge cases:
1. **Too many solutions:** Some unconstrained community boards have 100k+ valid solutions.
2. **Disconnected same-color regions:** Community boards can have separated islands sharing the same color, which breaks the `HashSet` shortcut—ironically bringing back the exact case where you need connected-component labeling (or that DFS I deleted earlier).

## What I'd Improve Next

If I revisit this project, a few things I'd clean up:
- Map color names dynamically instead of a hardcoded 10-variant `CellColor` enum, in case LinkedIn adds new colors.
- Label connected components so the solver supports disconnected same-color islands.
- Replace the tight polling loops in `open_browser.rs` with explicit WebDriver waits.

Links:
- Rust auto-solver: [abd0-omar/linkedin_queens](https://github.com/abd0-omar/linkedin_queens)
- Open-source Show Solution PR: [samimsu/queens-game#678](https://github.com/samimsu/queens-game/pull/678)
