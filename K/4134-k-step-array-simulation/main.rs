impl Solution {
  pub fn simulate_array(nums: Vec<i32>, k: i32) -> Vec<i32> {
    let mut nums = nums;
    let mut updated = nums.clone();
    let n = nums.len();
    (0..k).for_each(|_| {
      nums = updated.clone();
      for i in 0..n {
        if i > 0 && nums[i] > nums[i - 1] {
          updated[i] += 1;
        }
        if i < n - 1 && nums[i] <= nums[i + 1] {
          updated[i] -= 1;
        }
      }
    });
    updated
  }
}
