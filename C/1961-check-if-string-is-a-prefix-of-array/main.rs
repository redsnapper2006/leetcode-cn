impl Solution {
  pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
    let s = s.as_str();
    let mut end = 0usize;
    for w in &words {
      let next = end + w.len();
      if s.get(end..next) != Some(w.as_str()) {
        return false;
      }
      end = next;
      if end == s.len() {
        break;
      }
    }
    end == s.len()
  }
}
