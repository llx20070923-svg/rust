// Temp transform
use std::io;
fn main() {
    println!("Choose mod: input 1 Celsius->Farhrenhiet, input 2 Farhrenhiet->Celsius");

    let mut mode = String::new();
    io::stdin().read_line(&mut mode).expect("error");
    let mode = mode.trim().parse::<i32>().expect("type a number");

    if mode == 1 {
        println!("inpute celsius temp");
        let get_tmp_f: fn() -> f64 = input_num;
        let f_tmp = celsius_to_fahrenhiet(get_tmp_f());
        println!("Fahrenheit temp: {}", f_tmp);
    } else if mode == 2 {
        println!("inpute farhrenhiet temp");
        let get_tmp_c: fn() -> f64 = input_num;
        let c_tmp = fahrenhiet_to_celsius(get_tmp_c());
        println!("Celsius temp:{}", c_tmp);
    }
}

fn input_num() -> f64 {
    let mut number = String::new();
    io::stdin().read_line(&mut number).expect("error");
    match number.trim().parse::<f64>() {
        Ok(num) => num,
        Err(_) => 0.0,
    }
}

fn celsius_to_fahrenhiet(celsius: f64) -> f64 {
    let fahrenheit = celsius * (9.0 / 5.0) + 32.0;
    fahrenheit
}

fn fahrenhiet_to_celsius(fahrenhiet: f64) -> f64 {
    let celsius = (fahrenhiet - 32.0) * 5.0 / 9.0;
    celsius
}
