impl Solution {
  pub fn sort_jumbled(mapping: Vec<i32>, nums: Vec<i32>) -> Vec<i32> {
    let map_fn = |x: i32| -> i32 {
      if x == 0 {
        return mapping[0];
      }
      let mut xx = x;
      let mut buf: Vec<i32> = vec![];
      while xx > 0 {
        buf.push(xx % 10);
        xx /= 10;
      }
      buf.iter().rev().fold(0, |ret, &b| ret * 10 + mapping[b as usize])
    };

    let mut v = nums
      .iter()
      .enumerate()
      .map(|(idx, x)| (map_fn(*x), idx, *x))
      .collect::<Vec<(i32, usize, i32)>>();
    v.sort_unstable();
    v.into_iter().map(|x| x.2).collect()
  }
}
