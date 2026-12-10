use std::collections::HashMap;
impl Solution {
  pub fn array_change(nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
    let mut m: HashMap<i32, i32> = HashMap::new();
    for oper in operations.iter().rev() {
      m.insert(oper[0], *m.get(&oper[1]).unwrap_or(&oper[1]));
    }

    let mut ans: Vec<i32> = nums.clone();
    for x in ans.iter_mut() {
      if let Some(&v) = m.get(x) {
        *x = v;
      }
    }
    ans
  }
}
