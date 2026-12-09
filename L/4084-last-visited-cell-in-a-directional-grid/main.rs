impl Solution {
  pub fn last_visited_cell(grid: Vec<Vec<char>>) -> Vec<i32> {
    let (row, col) = (grid.len(), grid[0].len());
    let mut visited: Vec<Vec<bool>> = vec![vec![false; col]; row];

    let (mut r, mut c) = (0i32, 0i32);
    while true {
      visited[r as usize][c as usize] = true;
      let (nextr, nextc) = match grid[r as usize][c as usize] {
        'L' => (r, c - 1),
        'R' => (r, c + 1),
        'U' => (r - 1, c),
        _ => (r + 1, c),
      };

      if nextr < 0
        || nextr >= row as i32
        || nextc < 0
        || nextc >= col as i32
        || visited[nextr as usize][nextc as usize]
      {
        break;
      }
      (r, c) = (nextr, nextc);
    }
    vec![r, c]
  }
}
