use std::{io, process};

fn main() {
    loop {
        title();
        let conversion_type: char = get_conversion_type();
        if conversion_type == 'q' {
            quit_app();
        }

        let temperature: f64 = get_temperature();
        let converted_temp: f64 = convert_temp(conversion_type, temperature);
        print_outputs(conversion_type, temperature, converted_temp);
    }
}

fn title() {
    println!("-- Temperature converter --");
    println!("Type (q) at any prompt to quit.")
}

fn print_outputs(conversion_type: char, temp: f64, converted_temp: f64) {
    if conversion_type == 'c' {
        println!("Conversion: Celsius to Fahrenheit.");
        println!("Temperature entered: {:.1} Degrees Celsius", temp);
        println!(
            "Converted temperature: {:.1} Degrees Fahrenheit",
            converted_temp
        );
    } else {
        println!("Conversion: Fahrenheit to Celsius.");
        println!("Temperature entered: {:.1} Degrees Fahrenheit", temp);
        println!(
            "Converted temperature: {:.1} Degrees Celsius",
            converted_temp
        );
    }
}

fn get_temperature() -> f64 {
    loop {
        println!("What temperature would you like to convert?");
        let input: String = get_input();
        match input.trim().parse() {
            Ok(temp) => return temp,
            _ => println!("Enter a number"),
        }
    }
}

fn get_conversion_type() -> char {
    loop {
        println!("Are you converting from (c)Celsius or (f)Fahrenheit?");
        let input: String = get_input();
        match input.trim().parse() {
            Ok(char) if char == 'c' || char == 'f' || char == 'q' => return char,
            _ => println!("Please enter 'c', 'f' or 'q' to quit."),
        }
    }
}

fn get_input() -> String {
    let mut input: String = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Error reading line");
    if input.trim() == "q" {
        quit_app()
    } else {
        input
    }
}

fn convert_temp(conversion_type: char, temp: f64) -> f64 {
    if conversion_type == 'c' {
        celsius_to_fahrenheit(temp)
    } else {
        fahrenheit_to_celsius(temp)
    }
}

fn quit_app() -> ! {
    println!("Thank you for using the app, goodbye!");
    process::exit(0);
}

fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}
