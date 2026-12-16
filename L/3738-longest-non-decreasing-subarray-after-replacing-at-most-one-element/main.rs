impl Solution {
  pub fn longest_subarray(nums: Vec<i32>) -> i32 {
    let mut prev = 0usize;
    let n = nums.len();
    let mut range: Vec<(usize, usize, i32, i32, i32, i32)> = vec![];
    for i in 1..=n {
      if i == n || nums[i] < nums[i - 1] {
        range.push((
          prev,
          i - 1,
          nums[prev],
          if prev < n - 1 {
            nums[prev + 1]
          } else {
            nums[prev]
          },
          if i > 1 { nums[i - 2] } else { nums[i - 1] },
          nums[i - 1],
        ));
        prev = i;
      }
    }

    let mut ans = (range[0].1 - range[0].0) as i32 + 1;
    if range[0].1 < n - 1 {
      ans += 1;
    }

    for i in 1..range.len() {
      if range[i].2 >= range[i - 1].4 || range[i].3 >= range[i - 1].5 {
        ans = ans.max((range[i].1 - range[i - 1].0) as i32 + 1);
      } else {
        ans =
          ans.max((range[i].1 - range[i].0) as i32 + 1 + (range[i].1 < n - 1 || range[i].0 > 0));
      }
    }
    ans
  }
}
