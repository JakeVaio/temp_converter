use std::{io, process};

fn main() {
    loop {
        let conversion_type: char = get_conversion_type();
        if conversion_type == 'q' {
            quit_app();
        }

        let temperature: f64 = get_temperature();
        let converted_temp: f64 = convert_temp(conversion_type, temperature);
        println!(
            "Type: {}. Temp: {}. Converted temp: {:.1}",
            conversion_type, temperature, converted_temp
        );
    }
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
        println!("Are you converting from (c)Celsius or (f)Fahrenheit?. Press (q) to quit.");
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

fn convert_temp(conversion_type: char, temp: f64) -> f64 {
    if conversion_type == 'c' {
        celsius_to_fahrenheit(temp)
    } else {
        fahrenheit_to_celsius(temp)
    }
}

fn quit_app() {
    println!("Thank you for using the app, goodbye!");
    process::exit(1);
}

fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}
