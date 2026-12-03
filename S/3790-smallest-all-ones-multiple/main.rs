impl Solution {
  pub fn min_all_one_multiple(k: i32) -> i32 {
    let mut m: Vec<bool> = vec![false; k as usize];
    let mut n = 1i32;
    let mut digits = 1i32;
    while n % k != 0 {
      let offset = (n % k);
      if m[offset as usize] {
        return -1;
      }
      m[offset as usize] = true;

      n = offset * 10 + 1;
      digits += 1;
    }
    digits
  }
}
