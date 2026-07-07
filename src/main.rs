use std::io;
fn main() {
    println!("What's the temperature here ?");

    let weather_value: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Reading error");
        match input.trim().parse::<i32>() {
            Ok(n) => break n,
            Err(_) => println!("Not valid Number, retry"),
        }
    };
    let mut weather_type = String::new();

    println!("F° or C° ?");

    io::stdin()
        .read_line(&mut weather_type)
        .expect("Wrong weather type");

    let type_upper = weather_type.trim().to_uppercase();

    while type_upper != "F" && type_upper != "C" {
        weather_type = String::new();
        println!("Please type C or F");
        io::stdin()
            .read_line(&mut weather_type)
            .expect("Wrong weather type");
    }
    if type_upper == "F" {
        let cels_numb = (weather_value - 32) * 5 / 9;
        println!("The weather at your home is {} degree Celsius", cels_numb)
    } else if type_upper == "C" {
        let cels_numb = (weather_value * 9 / 5) + 32;
        println!(
            "The weather at your home is {} degree Fahrenheit",
            cels_numb
        )
    }
}
