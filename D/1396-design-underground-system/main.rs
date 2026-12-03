use std::collections::HashMap;

struct UndergroundSystem {
  s_e: HashMap<(String, String), (i32, i32)>,
  i_s: HashMap<i32, (String, i32)>,
}

impl UndergroundSystem {
  fn new() -> Self {
    Self {
      s_e: HashMap::new(),
      i_s: HashMap::new(),
    }
  }

  fn check_in(&mut self, id: i32, station_name: String, t: i32) {
    self.i_s.insert(id, (station_name, t));
  }

  fn check_out(&mut self, id: i32, station_name: String, t: i32) {
    if let Some((start_name, start_time)) = self.i_s.remove(&id) {
      let v = self.s_e.entry((start_name, station_name)).or_insert((0, 0));
      v.0 += 1;
      v.1 += t - start_time;
    }
  }

  fn get_average_time(&self, start_station: String, end_station: String) -> f64 {
    let (cnt, time) = self.s_e.get(&(start_station, end_station)).unwrap();
    *time as f64 / *cnt as f64
  }
}
