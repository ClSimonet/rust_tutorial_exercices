use std::io;

fn main() {
    let mut caption = String::new();

    println!("Please enter a sentence and we will magically transform it into pig latin:");
    io::stdin()
        .read_line(&mut caption)
        .expect("Failed to read line");

    let sentence_english = caption;

    convert_to_pig_latin(&sentence_english);
}

fn convert_to_pig_latin(sentence: &String) {
    let mut pig_latin_string = String::new();

    for word in sentence.split_whitespace() {
        let first_char = word.chars().next().unwrap();
        if !first_char.is_alphabetic() {
            println!("Not alphabetic\n");
            continue;
        };

        match first_char {
            'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'A' | 'E' | 'I' | 'O' | 'U' | 'Y' => {
                //
                // Vowel => "-hay" appended to the original word
                //
                pig_latin_string.push_str(&vowel_pig_latin(word));
            }
            _ => {
                //
                // Consonant => first letter removed and "-{first_letter}ay" appended to the original word
                //
                pig_latin_string.push_str(&consonant_pig_latin(word, &first_char));

            }
        };
    }

    println!("Your new sentence is:\n{}", pig_latin_string);
}

pub fn vowel_pig_latin(word: &str) -> String {
    word.chars().as_str().to_owned() + &"-hay "
}

pub fn consonant_pig_latin(word: &str, first_char: &char) -> String {
    let mut word_pig_latin: String = String::new();
    // Get the chars from the word (chars is an iterator type)
    let mut char_iter = word.chars();
    // Move the iterator in order to remove the first character of the "string""
    char_iter.next();
    // Reconstruct the string (collection of chars) from the char iterator
    let truncated_word: String = char_iter.collect();

    word_pig_latin.push_str(truncated_word.as_str());
    word_pig_latin.push_str("-");
    word_pig_latin.push_str(first_char.to_string().as_str());
    word_pig_latin.push_str("ay ");

    return word_pig_latin;
}
