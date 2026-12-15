impl Solution {
  pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let rows = land.len();
    let cols = land[0].len();

    let mut dp: Vec<Option<(usize, usize)>> = vec![None; cols];
    let mut ans: Vec<Vec<i32>> = vec![];
    for r in 0..rows {
      for c in 0..cols {
        if land[r][c] == 0 {
          dp[c] = None;
          continue;
        }
        dp[c] = dp[c].or(if c > 0 { dp[c - 1] } else { None }).or(Some((r, c)));

        if (r == rows - 1 || land[r + 1][c] == 0) && (c == cols - 1 || land[r][c + 1] == 0) {
          let (pr, pc) = dp[c].unwrap();
          ans.push(vec![pr as i32, pc as i32, r as i32, c as i32]);
        }
      }
    }
    ans
  }
}
