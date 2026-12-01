impl Solution {
  pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
    let (a, b, c, n) = (a as i64, b as i64, c as i64, n as i64);
    let gcd = |x: i64, y: i64| -> i64 {
      let (mut x, mut y) = (x, y);
      while y != 0 {
        let t = y;
        y = x % y;
        x = t;
      }
      x
    };

    let lcm_ab = a / gcd(a, b) * b;
    let lcm_bc = b / gcd(b, c) * c;
    let lcm_ac = a / gcd(a, c) * c;
    let lcm_abc = lcm_ab / gcd(lcm_ab, c) * c;
    let count = |m: i64| -> i64 {
      m / a + m / b + m / c - m / lcm_ab - m / lcm_bc - m / lcm_ac + m / lcm_abc
    };

    let mn = a.min(b).min(c);
    let (mut start, mut end) = (mn, mn * n);
    while start < end {
      let m = start + (end - start) / 2;
      if count(m) >= n {
        end = m;
      } else {
        start = m + 1;
      }
    }
    start as i32
  }
}
