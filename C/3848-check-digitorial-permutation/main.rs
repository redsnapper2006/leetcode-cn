impl Solution {
  pub fn is_digitorial_permutation(n: i32) -> bool {
    let factorial = vec![1, 1, 2, 6, 24, 120, 720, 5040, 40320, 362880];

    let mut digits = vec![0i32; 10];
    let mut n = n;
    let mut sum = 0i32;
    while n > 0 {
      let d = (n % 10) as usize;
      digits[d] += 1;
      sum += factorial[d];
      n /= 10;
    }
    while sum > 0 {
      digits[(sum % 10) as usize] -= 1;
      sum /= 10;
    }
    digits.iter().all(|x| *x == 0)
  }
}
