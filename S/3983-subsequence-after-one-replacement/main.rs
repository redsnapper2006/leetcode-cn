impl Solution {
  pub fn can_make_subsequence(s: String, t: String) -> bool {
    let sb = s.as_bytes();
    let tb = t.as_bytes();
    if sb.len() == 1 {
      return true;
    }
    let mut left: Vec<i32> = vec![-1; t.len()];
    let mut right: Vec<i32> = vec![-1; t.len()];

    let mut s_idx = 0i32;
    for i in 0..tb.len() {
      if i > 0 {
        left[i] = left[i - 1];
      }
      if s_idx < sb.len() as i32 && sb[s_idx as usize] == tb[i] {
        left[i] = s_idx;
        s_idx += 1;
      }
    }
    s_idx = sb.len() as i32 - 1;
    for i in (0..tb.len()).rev() {
      if i < tb.len() - 1 {
        right[i] = right[i + 1];
      }
      if s_idx >= 0 && sb[s_idx as usize] == tb[i] {
        right[i] = s_idx;
        s_idx -= 1;
      }
    }

    for i in 0..tb.len() - 1 {
      if left[i] == sb.len() as i32 - 2
        || right[i + 1] == 1
        || left[i] + 1 == right[i + 1]
        || i + 2 < tb.len() && right[i + 2] >= 0 && left[i] + 2 >= right[i + 2]
      {
        return true;
      }
    }
    false
  }
}
