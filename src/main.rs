use std::{io, process};

fn main() {
    let conversion_type: char = get_conversion_type();
    let temperature: f64 = get_temperature();
    decide_conversion_type(conversion_type, temperature);
    println!("Type: {}. Temp: {}.", conversion_type, temperature);
}

fn get_temperature() -> f64 {
    loop {
        println!("What temperature would you like to convert?");
        let mut input: String = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse() {
            Ok(temp) => return temp,
            _ => println!("Enter a number"),
        }
    }
}

fn get_conversion_type() -> char {
    loop {
        println!("Are you converting from (c)Celsius or (f)Fahrenheit?");
        let mut input: String = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse() {
            Ok(char) if char == 'c' || char == 'f' || char == 'q' => return char,
            _ => println!("Please enter 'c', 'f' or 'q' to quit."),
        }
    }
}

fn decide_conversion_type(conversion_type: char, _temp: f64) {
    if conversion_type == 'c' {
        // Celsius to Fahrenheit
    } else if conversion_type == 'f' {
        // Fahrenheit to Celsius
    } else {
        //quit_app();
    }
}

fn _quit_app() {
    println!("Thank you for using the app, goodbye!");
    process::exit(1);
}
