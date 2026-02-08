use std::io;

fn main() {
    let n: u8;
    let mut n_1: u32 = 1;
    let mut n_2: u32 = 0;
    let mut result: u32 = 0;

    loop {
        println!("Please enter the number of fibonacci number(s) to generate:");

        let mut iteration = String::new();
        io::stdin()
            .read_line(&mut iteration)
            .expect("Failed to read the entry");
        
        n = match iteration.trim().parse() {
            Ok(i) => i,
            Err(_) => {
                println!("Please enter a valid integer");
                continue;
            }
        };
        break;
    }

    match n {
        0 => println!("The 0 Fibonacci number is 0"),
        1 => println!("The 1st Fibonacci number is 1"),
        other => {
            for _i in 2..=other {
                result = n_1 + n_2;
                n_2 = n_1;
                n_1 = result;
                //println!("[D] The {}th Fibonacci number is {}, n-1 is {}, n-2 is {}", i, result, n_1, n_2);
            }

            println!("The {}th Fibonacci number is {}", n, result);
        }
    }
}
