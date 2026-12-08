impl Solution {
  pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
    let mut buf: Vec<i64> = vec![0; nums.len()];
    let mut sum: i64 = 0;
    for i in 0..nums.len() {
      sum += nums[i] as i64;
      buf[i] = sum;
    }

    let mut ans: i32 = 0;
    let mut min: i64 = i64::MAX;
    for i in 0..nums.len() {
      let v = (buf[i] / (i + 1) as i64
        - (sum - buf[i])
          / (if i == nums.len() - 1 {
            1
          } else {
            (nums.len() - i - 1) as i64
          }))
      .abs();

      if min > v {
        min = v;
        ans = i as i32;
      }
    }
    ans
  }
}
