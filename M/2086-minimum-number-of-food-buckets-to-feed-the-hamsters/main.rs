impl Solution {
  pub fn minimum_buckets(hamsters: String) -> i32 {
    let bb = hamsters.as_bytes();
    let mut ans: i32 = 0;
    let mut last_bucket = -1i32;
    for i in 0..bb.len() {
      if bb[i] != b'H' || i > 0 && last_bucket == i as i32 - 1 {
        continue;
      }
      if i < bb.len() - 1 && bb[i + 1] == b'.' {
        last_bucket = i as i32 + 1;
        ans += 1;
      } else if i > 0 && bb[i - 1] == b'.' {
        last_bucket = i as i32 - 1;
        ans += 1;
      } else {
        return -1;
      }
    }
    ans
  }
}
