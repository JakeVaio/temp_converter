use std::io;

fn main() {
    let _conversion_type: char = get_conversion_type();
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

fn _decide_conversion_type(conversion_type: char) {
    if conversion_type == 'c' {
        // Celsius to Fahrenheit
    } else if conversion_type == 'f' {
        // Fahrenheit to Celsius
    } else {
        // Quit
    }
}
