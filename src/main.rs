use std::collections::HashMap;
use std::fs::File;

use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()>{
    println!("Hello, world!");

    let _ = solve_day_1();

    Ok(())
}

fn solve_day_1() -> io::Result<()>{
    let input_path = "inputs/day1.txt";
    let file = File::open(input_path)?;

    let reader = BufReader::new(file);

    let mut id_counts = HashMap::<u32, u32>::new();

    let mut max_count_1 = 0;
    let mut max_count_2 = 0;
    let mut max_count_3 = 0;

    let mut max_count_index_1 = 0;
    let mut max_count_index_2 = 0;
    let mut max_count_index_3 = 0;

    for line in reader.lines() {
        let line = line?;

        let line_number: u32 = line.parse().unwrap();

        if !id_counts.contains_key(&line_number) {
            id_counts.insert(line_number, 0);
        }

        let count_ref = id_counts.get_mut(&line_number).unwrap();
        *count_ref += 1;

        if *count_ref >= max_count_1 {
            max_count_3 = max_count_2;
            max_count_2 = max_count_1;
            max_count_1 = *count_ref;

            max_count_index_3 = max_count_index_2;
            max_count_index_2 = max_count_index_1;
            max_count_index_1 = line_number;
        }
    }

    println!("{}, {}, {}", max_count_index_1, max_count_index_2, max_count_index_3);
    println!("{}, {}, {}", max_count_1, max_count_2, max_count_3);

    println!("{}", max_count_index_1 * max_count_index_2 * max_count_index_3);

    Ok(())
}
