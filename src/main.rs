struct Coffee {
    name: String,
    price: f64,
    size: String,
}

impl Coffee {
    fn new(name: String, price: f64, size: String) -> Self {
        Self { name, price, size }
    }
}

fn main() {
    let name = String::from("Espresso");
    let price = 1.5;
    let size = String::from("Small");
    let coffee = Coffee::new(name, price, size);
    println!("Coffee: {} {} {}", coffee.name, coffee.price, coffee.size);
}
