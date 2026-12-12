impl Solution {
  pub fn max_product(nums: Vec<i32>) -> i64 {
    let (mut p1, mut p2) = (0i64, 0i64);
    for p in &nums {
      let pabs = p.abs() as i64;
      if pabs > p1 {
        p2 = p1;
        p1 = pabs;
      } else if pabs > p2 {
        p2 = pabs;
      }
    }

    p1 * p2 * 100000
  }
}
