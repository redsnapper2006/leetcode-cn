impl Solution {
  pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
    let mut bb = s.into_bytes();
    let n = bb.len();

    let mut conn: Vec<Vec<i32>> = vec![vec![]; n];
    for p in &pairs {
      conn[p[0] as usize].push(p[1]);
      conn[p[1] as usize].push(p[0]);
    }

    let mut visited: Vec<bool> = vec![false; n];

    fn recur(conn: &Vec<Vec<i32>>, idx: i32, visited: &mut [bool], graph: &mut Vec<i32>) {
      for &nxt in &conn[idx as usize] {
        if visited[nxt as usize] {
          continue;
        }
        visited[nxt as usize] = true;
        graph.push(nxt);
        recur(conn, nxt, visited, graph);
      }
    }

    for i in 0..n {
      if visited[i] || conn[i].len() == 0 {
        continue;
      }
      let mut graph: Vec<i32> = vec![i as i32];
      visited[i] = true;
      recur(&conn, i as i32, &mut visited, &mut graph);
      let mut buf: Vec<u8> = vec![];
      for &g in &graph {
        buf.push(bb[g as usize]);
      }
      buf.sort_unstable();
      graph.sort_unstable();
      for j in 0..graph.len() {
        bb[graph[j] as usize] = buf[j];
      }
    }
    String::from_utf8(bb).unwrap()
  }
}
