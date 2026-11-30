use std::{collections::HashMap, vec};
struct Cashier {
    purchase_count: i32,
    purchase_discount_n: i32,
    discount: f64,
    product_prices: HashMap<i32, f64>
}


impl Cashier {

    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let mut total_discount: f64 = match discount {
            d if d > 0 => (d as f64)/100.0,
            _ => 0.0
        };

        let mut product_prices = HashMap::<i32, f64>::new();
        for i in 0..products.len() {
            product_prices.insert(products[i], prices[i] as f64);
        }

        Self { purchase_count: 0, purchase_discount_n: n, discount : total_discount as f64,  product_prices: product_prices}
    }
    
    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let mut total_bill: f64 = 0.0;
        for i in 0..product.len() {
            let qty = amount[i] as f64;
            let product_price = self.product_prices[&product[i]];
            let bill = qty* product_price;
            total_bill += bill;
        }

        self.purchase_count += 1;

        if self.purchase_count == self.purchase_discount_n {
            total_bill = total_bill - (total_bill * self.discount);
            self.purchase_count = 0;
        }

        total_bill
    }
}
