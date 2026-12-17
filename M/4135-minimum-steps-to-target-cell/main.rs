use std::collections::VecDeque;

impl Solution {
  pub fn min_steps_to_target(grid: Vec<Vec<i32>>, target: Vec<i32>) -> i32 {
    let cords = vec![(8, 0, -1), (4, 1, 0), (2, 0, 1), (1, -1, 0)];

    let rows = grid.len();
    let cols = grid[0].len();
    let mut q: VecDeque<(i32, i32, i32)> = VecDeque::new();
    let mut visited: Vec<Vec<bool>> = vec![vec![false; cols]; rows];

    let mut init = |r: usize, c: usize, bit: i32| {
      if !visited[r][c] && grid[r][c] & bit != 0 {
        visited[r][c] = true;
        q.push_back((r as i32, c as i32, 1));
      }
    };

    for r in 0..rows {
      init(r, 0, 8);
      init(r, cols - 1, 2);
    }
    for c in 0..cols {
      init(0, c, 1);
      init(rows - 1, c, 4);
    }

    while !q.is_empty() {
      let (r, c, s) = q.pop_front().unwrap();
      if r == target[0] && c == target[1] {
        return s;
      }

      for (b, rs, cs) in vec![(8, 0, -1), (4, 1, 0), (2, 0, 1), (1, -1, 0)] {
        if grid[r as usize][c as usize] & b != 0
          && r + rs >= 0
          && r + rs < rows as i32
          && c + cs >= 0
          && c + cs < cols as i32
          && !visited[(r + rs) as usize][(c + cs) as usize]
        {
          visited[(r + rs) as usize][(c + cs) as usize] = true;
          q.push_back((r + rs, c + cs, s + 1));
        }
      }
    }
    -1
  }
}
