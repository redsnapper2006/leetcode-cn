struct Cashier {
  t: i32,
  n: i32,
  discount: i32,
  pp: Vec<i32>,
}

impl Cashier {
  fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
    let mut pp = vec![0; 201];
    for i in 0..products.len() {
      pp[products[i] as usize] = prices[i];
    }
    Cashier {
      t: 0,
      n: n,
      discount: discount,
      pp: pp,
    }
  }

  fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
    self.t += 1;
    let mut sum = 0.0f64;
    for i in 0..product.len() {
      sum += (amount[i] * self.pp[product[i] as usize]) as f64;
    }
    if self.t % self.n == 0 {
      sum *= (100 - self.discount) as f64 / 100 as f64;
    }
    sum
  }
}
