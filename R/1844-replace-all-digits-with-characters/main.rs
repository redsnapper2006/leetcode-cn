impl Solution {
  pub fn replace_digits(s: String) -> String {
    let mut bb = s.into_bytes();
    for i in (1..bb.len()).step_by(2) {
      bb[i] += bb[i - 1] - b'0';
    }
    String::from_utf8(bb).unwrap()
  }
}
