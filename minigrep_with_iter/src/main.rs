use std::env;
use std::fs;
use std::process;
use std::error::Error;

use minigrep::search_case_sensitive;
use minigrep::search_case_insensitive;

fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1); 
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    // For the moment, it doesn't work because `search_case_insensitive` and
    // `search_case_sensitive` are two closure and they return an opaque type 
    // that can never be same between the two.
    /*
    let results_iter;
    if config.ignore_case {
        results_iter = search_case_insensitive(&config.query, &contents);
    } else {
        results_iter = search_case_sensitive(&config.query, &contents);
    };

    for line in results_iter {
        println!("{line}");
    }
    */

    Ok(())
}

struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    fn build(
        mut args: impl Iterator<Item = String>,
    ) -> Result<Config, &'static str> {
        args.next(); // the first arg is the name of the program, ignore it

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };

        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config { query, file_path, ignore_case })
    }
}