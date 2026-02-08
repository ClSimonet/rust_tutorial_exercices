pub fn search_case_sensitive<'a>(query: &str, contents: &'a str)
    -> impl Iterator<Item = &'a str> {
    contents
        .lines() // break contents into an iterator over lines as str
        .filter(|line| line.contains(&query.to_string())) // modify the iterator to contain only the lines that match query
        // `.contains()` needs an owned value or Rust generates an error but I 
        // don't want to make `search_case_sensitive()` own `query` so it is 
        // converted to a Stringand `.contains()` only accepts &String but not
        // String as a pattern thus the `&` to capture it by reference.
} 

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) 
    -> impl Iterator<Item = &'a str> {
    contents
        .lines()
        .filter(|line| line.to_lowercase()
                           .contains(&query.to_lowercase()))
    // `query.to_lowercase()` returns a `String` and `.contains()` only
    // accepts &String but not String as a pattern thus the `&` to capture it
    // by reference.
}

 /*
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(
            "safe, fast, productive.", 
            search_case_sensitive(query, contents).next().unwrap()
        );
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(
            "Rust:", "Trust me.", 
            search_case_insensitive(query, contents).next().unwrap()
        );
    }
}
*/