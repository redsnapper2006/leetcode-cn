impl Solution {
  pub fn calculate_score(word: String, chars: String, limits: Vec<i32>) -> i32 {
    let mut cnt = [0i32; 26];
    for (i, c) in chars.bytes().enumerate() {
      let offset = (c - b'a') as usize;
      cnt[offset] = limits[i];
    }
    let mut ans = 0i32;
    for b in word.bytes() {
      let offset = (b - b'a') as usize;
      ans += if cnt[offset] > 0 { 1 } else { 0 };
      cnt[offset] -= 1;
    }
    ans
  }
}
