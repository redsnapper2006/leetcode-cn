impl Solution {
  pub fn appeal_sum(s: String) -> i64 {
    let mut pos = [0i64; 26];
    let bb = s.as_bytes();
    let mut ans = 0i64;
    let mut sum = 0i64;
    for (idx, b) in s.bytes().enumerate() {
      let offset = (b - b'a') as usize;
      sum -= pos[offset];
      pos[offset] = idx as i64 + 1;
      sum += pos[offset];
      ans += sum;
    }
    ans
  }
}
