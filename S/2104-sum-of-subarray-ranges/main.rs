impl Solution {
  pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
    let n = nums.len();
    if n < 2 {
      return 0;
    }
    let mono_bounds = |nums: &[i32],
                       pop_fn: fn(&i32, &i32) -> bool,
                       sentinel: i32,
                       start: i32,
                       end: i32,
                       step: i32|
     -> Vec<i32> {
      let n = nums.len();
      let mut ans = vec![sentinel; n];
      let mut stack: Vec<usize> = Vec::with_capacity(n);

      let mut idx = start;
      while idx != end {
        while let Some(&top) = stack.last() {
          if pop_fn(&nums[top], &nums[idx as usize]) {
            stack.pop();
          } else {
            break;
          }
        }
        if let Some(&top) = stack.last() {
          ans[idx as usize] = top as i32;
        }
        stack.push(idx as usize);
        idx += step;
      }

      ans
    };

    let left_min = mono_bounds(&nums, |top, cur| top > cur, -1, 0, n as i32, 1);
    let right_min = mono_bounds(&nums, |top, cur| top >= cur, n as i32, n as i32 - 1, -1, -1);
    let left_max = mono_bounds(&nums, |top, cur| top <= cur, -1, 0, n as i32, 1);
    let right_max = mono_bounds(&nums, |top, cur| top < cur, n as i32, n as i32 - 1, -1, -1);

    let mut sum_min: i64 = 0;
    let mut sum_max: i64 = 0;
    for i in 0..n {
      let li = i as i64 - left_min[i] as i64;
      let ri = right_min[i] as i64 - i as i64;
      let la = i as i64 - left_max[i] as i64;
      let ra = right_max[i] as i64 - i as i64;
      let v = nums[i] as i64;
      sum_min += li * ri * v;
      sum_max += la * ra * v;
    }
    sum_max - sum_min
  }
}
