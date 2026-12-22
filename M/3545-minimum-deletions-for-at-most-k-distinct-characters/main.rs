impl Solution {
  pub fn min_deletion(s: String, k: i32) -> i32 {
    let k = k as usize;
    let mut cnt = [0i32; 26];
    for &b in s.as_bytes() {
      cnt[(b - b'a') as usize] += 1;
    }
    cnt.sort_unstable();
    cnt.iter().take(26 - k).sum()
  }
}
