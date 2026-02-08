fn main() {
    let body = [
        "And a partridge in a pear tree.\n",
        "Two turtle doves,",
        "Three French hens,",
        "Four calling birds,",
        "Five gold rings,",
        "Six geese a-laying,",
        "Seven swans a-swimming,",
        "Eight maids a-milking,",
        "Nine ladies dancing,",
        "Ten lords a-leaping,",
        "Eleven pipers piping,",
        "Twelve drummers drumming,"
    ];

    for i in 1..=12 {
        match i {
            1 => {
                println!("On the 1st day of Christmas my true love sent to me\nA partridge in a pear tree.\n"); 
                continue;
            },
            2 => {println!("On the 2nd day of Christmas my true love sent to me");},
            3 => {println!("On the 3rd day of Christmas my true love sent to me");},
            other => {println!("On the {}th day of Christmas my true love sent to me", other);}
        }
        for j in (0..i).rev() {
            println!("{}", body[j]);
        }
    }
}
