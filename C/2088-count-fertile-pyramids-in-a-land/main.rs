impl Solution {
  pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
    let calc = |grid: &Vec<Vec<i32>>| -> i32 {
      let mut ans = 0i32;
      let rows = grid.len();
      let cols = grid[0].len();
      let max_h = (rows.max(cols) + 1) / 2;
      let mut prev = vec![vec![0i32; max_h]; cols];

      for r in 0..rows {
        let mut sum = vec![vec![0i32; max_h]; cols];
        let mut buf = vec![0i32; cols];
        for c in 0..cols {
          if grid[r][c] == 0 {
            continue;
          }
          buf[c] = if c > 0 { buf[c - 1] } else { 0 } + 1;

          let mut b = buf[c];
          if b > 2 && b % 2 == 0 {
            b -= 1;
          }

          for s in (1..=b).step_by(2) {
            let diff = s as usize / 2;
            if diff == 0 {
              sum[c][diff] = 1;
              continue;
            }
            if c <= 1 || prev[c - 1][diff - 1] <= 0 {
              break;
            }
            sum[c][diff] += prev[c - 1][diff - 1];
            ans += 1;
          }
        }
        std::mem::swap(&mut prev, &mut sum);
      }
      ans
    };
    let a1 = calc(&grid);

    let mut grid = grid;
    grid.reverse();

    a1 + calc(&grid)
  }
}
