use std::io;

fn main() {
    let conversion_to_f: bool;
    let temp_to_convert: f64;
    
    loop {
        println!("Would you like to convert from Celsius to Fahrenheit (1) or from Fahrenheit to Celsius (2)?");
        println!("Please enter your selection:");

        loop {
            let mut conversion_in = String::new();
            io::stdin()
                .read_line(&mut conversion_in)
                .expect("Failed to read the entry");

            match conversion_in.trim().parse::<u8>() {
                Ok(conv) => {
                    //println!("[D]- Conversion desired: {}", conv);
                    match conv {
                        1 => conversion_to_f = false,
                        2 => conversion_to_f = true,
                        _ => {
                            println!("Please select either 1 or 2.");
                            continue;
                        }
                    }
                }
                Err(_) => {
                    println!("Please enter a valid number.");
                    continue;
                }
            }
            break;
        }

        println!("Please enter the temperature you would like to convert:");

        loop {
            let mut temperature_in = String::new();
            io::stdin()
                .read_line(&mut temperature_in)
                .expect("Failed to read the entry");

            match temperature_in.trim().parse::<f64>() {
                Ok(temp) => {
                    println!("Number entered: {}", temp);
                    temp_to_convert = temp;
                }
                Err(_) => {
                    println!("Please enter a valid number.");
                    continue;
                }
            }
            break;
        }
        break;
    }

    //println!("[D]- Conversion to Fahrentheit? {}", conversion_to_f);
    //println!("[D]- Value passed to function: {}", temp_to_convert);

    if conversion_to_f == true {
        let converted_temp = conv_c_to_f(temp_to_convert);
        println!("It corresponds to {} Fahrenheit.", converted_temp);
    } else {
        let converted_temp = conv_f_to_c(temp_to_convert);
        println!("It corresponds to {} Celsius.", converted_temp);

    }
}

fn conv_f_to_c (temp: f64) -> f64 {
    //println!("Value received in function: {}", temp);
    let intermediary_temp = (temp - 32.0) * 5.0 / 9.0;
    //println!("Value computed in function: {}", intermediary_temp);
    return intermediary_temp;
}

fn conv_c_to_f (temp: f64) -> f64 {
    //println!("Value received in function: {}", temp);
    let intermediary_temp = temp * 9.0 / 5.0 + 32.0;
    //println!("Value computed in function: {}", intermediary_temp);
    return intermediary_temp;
}
