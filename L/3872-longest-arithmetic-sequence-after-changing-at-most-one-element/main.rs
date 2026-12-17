impl Solution {
  pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
    let mut range: Vec<(usize, usize, i32)> = vec![];
    let mut prev = nums[1] - nums[0];
    let mut start = 0usize;
    let n = nums.len();
    for i in 1..n {
      if nums[i] - nums[i - 1] != prev {
        range.push((start, i - 1, prev));
        prev = nums[i] - nums[i - 1];
        start = i - 1;
      }
    }
    range.push((start, n - 1, prev));

    let mut ans = 0usize;
    for i in 0..range.len() {
      if i + 3 < range.len()
        && nums[range[i].1] + 2 * range[i].2 == nums[range[i + 3].0]
        && range[i].2 == range[i + 3].2
      {
        ans = ans.max(range[i + 3].1 - range[i].0 + 1)
      } else if i + 2 < range.len()
        && (nums[range[i].1] + 2 * range[i].2 == nums[range[i + 2].1]
          || nums[range[i].0] + 2 * range[i + 2].2 == nums[range[i + 2].0])
      {
        ans = ans.max(range[i + 2].1 - range[i].0 + 1)
      } else {
        let mut dis = range[i].1 - range[i].0 + 1;
        if range[i].1 < n - 1 || range[i].0 > 0 {
          dis += 1;
        }
        ans = ans.max(dis);
      }
    }
    ans as i32
  }
}
