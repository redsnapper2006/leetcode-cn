impl Solution {
  pub fn resulting_string(s: String) -> String {
    let mut stack: Vec<u8> = vec![];

    s.as_bytes().iter().for_each(|&b| {
      if let Some(&prev) = stack.last()
        && ((b as i32 - prev as i32).abs() == 1 || (b as i32 - prev as i32).abs() == 25)
      {
        stack.pop();
        continue;
      }
      stack.push(b);
    });

    String::from_utf8(stack).unwrap()
  }
}
