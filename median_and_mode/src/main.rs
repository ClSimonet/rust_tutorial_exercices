use std::collections::HashMap;

use rand::Rng;

fn main() {
    let mut list: Vec<u8> = Vec::new();

    for _i in 0..20 {
        let num = rand::thread_rng().gen_range(1..=10);
        //println!("pushing {}", num);
        list.push(num);
    }

    println!("The list is:");
    for char in &list {
        print!("{} ", char);
    }
    println!("\t({} numbers)", list.len());

    find_median(&list);

    find_mode(&list);
}

fn find_median(list: &Vec<u8>) {

    let mut sorted_list: Vec<u8> = list.clone();
    sorted_list.sort();
    println!("The sorted list is:");
    for char in &sorted_list {
        print!("{} ", char);
    }
    print!("\n");

    let median_index;
    if (sorted_list.len() % 2) == 1 {
        // Odd number of elements
        median_index = sorted_list.len() / 2; 
    } else {
        // Pair number of elements
        median_index = sorted_list.len() / 2 - 1; 
    }

    match sorted_list.get(median_index) {
        Some(m) => println!("* The median is {} *\n", m),
        _ => println!("Failed to retrieve the median...\n"),
    }
}

fn find_mode(list: &Vec<u8>) {

    let mut occurences_map = HashMap::new();
    for num in list {
        let count = occurences_map.entry(num).or_insert(0);
        *count += 1;
    }

    println!("These are the occurences of the numbers:");
    for (k, v) in occurences_map.iter() {
        println!("{k} \t=> {v} times");
    }
    // Kinda does the same in only one call but uglier
    //println!("{occurences_map:?}");

    let mut mode: Option<u8> = None;
    let mut most_occ: u8 = 0;
    for (k, v) in occurences_map.iter() {
        if *v > most_occ {
            mode = Some(**k);
            most_occ = *v;
        }
    }

    match mode {
        Some(m) => println!("* The mode is {} *\n", m),
        None => println!("Failed to find the mode...\n"),
    }
}
