impl Solution {
  pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
    let offset = |c: u8| -> usize {
      match c {
        b'0'..=b'9' => (c - b'0') as usize,
        b'a'..=b'z' => (c - b'a') as usize + 10,
        _ => (c - b'A') as usize + 36,
      }
    };

    let mut m: Vec<i64> = (0..62).map(|i| 1i64 << i).collect();
    for mp in &mappings {
      m[offset(mp[0] as u8)] |= 1i64 << offset(mp[1] as u8);
    }

    let sb = s.as_bytes();
    let subb = sub.as_bytes();

    sb.windows(subb.len()).any(|win| {
      win.iter().enumerate().all(|(j, &c)| {
        let sub_c = subb[j];
        c == sub_c || m[offset(sub_c)] & (1i64 << offset(c)) != 0
      })
    })
  }
}

struct Solution {}

fn main() {
  println!(
    "{}",
    Solution::match_replacement(
      "fool3e7bar".to_string(),
      "leet".to_string(),
      vec![vec!['e', '3'], vec!['t', '7'], vec!['t', '8']]
    )
  );
}
