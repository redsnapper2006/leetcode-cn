impl Solution {
  pub fn decrypt_message(s: String) -> String {
    let mut bb = s.into_bytes();
    let (mut start, mut end): (Option<usize>, Option<usize>) = (None, None);

    let mut offset = 0i32;
    let mut idx = 0usize;
    let mut replace = |bb: &mut Vec<u8>,
                       offset: i32,
                       start: &mut Option<usize>,
                       end: &mut Option<usize>,
                       idx: &mut usize| {
      let offset = offset % 26;
      let offset = offset as u8;
      for i in start.unwrap()..end.unwrap() {
        bb[i] = if bb[i] - b'a' >= offset {
          bb[i] - offset
        } else {
          bb[i] + 26 - offset
        };
      }
      bb.drain(end.unwrap()..*idx);
      *idx = end.unwrap();
      *start = None;
      *end = None;
    };

    while idx < bb.len() {
      match bb[idx] {
        b'#' => {
          end = Some(idx);
          offset = 0;
        }
        b'0'..=b'9' => {
          offset = offset * 10 + (bb[idx] - b'0') as i32;
        }
        b' ' => {
          replace(&mut bb, offset, &mut start, &mut end, &mut idx);
        }
        _ => {
          if let None = start {
            start = Some(idx);
          }
        }
      };
      idx += 1;
    }

    replace(&mut bb, offset, &mut start, &mut end, &mut idx);

    String::from_utf8(bb).unwrap()
  }
}
