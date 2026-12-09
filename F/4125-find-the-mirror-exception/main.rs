impl Solution {
  pub fn find_mirror_exception(nums: Vec<i32>) -> i32 {
    let mut hit: Vec<bool> = vec![false; 101];

    for &n in &nums {
      hit[n as usize] = true;
    }

    for &n in &nums {
      let mut nn = n;
      let mut mirror = 0i32;
      while nn > 0 {
        mirror = mirror * 10 + nn % 10;
        nn /= 10;
      }
      hit[n as usize] &= hit[mirror as usize];
    }
    for &n in &nums {
      if !hit[n as usize] {
        return n;
      }
    }
    -1
  }
}
