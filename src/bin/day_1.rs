use std::collections::HashMap;
use std::fs;

fn main() {
    let file_name = "files/day_1_data.txt";
    let contents = fs::read_to_string(file_name).unwrap();
    let numbers: Vec<usize> = contents
        .split_whitespace()
        .map(|s| s.parse::<usize>())
        .collect::<Result<Vec<usize>, _>>()
        .unwrap();

    result(numbers);
}

fn result(nums: Vec<usize>) {
    let mut counter: HashMap<usize, usize> = HashMap::new();
    for num in nums {
        counter
            .entry(num)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut counter_sorted: Vec<(usize, usize)> = counter.iter().map(|(k, v)| (*k, *v)).collect();
    counter_sorted.sort_by_key(|e| e.1);

    let l = counter_sorted.len();
    let top = &counter_sorted[l - 3..];
    let bottom = &counter_sorted[..3];

    let mut top_keys: Vec<usize> = Vec::new();
    for e in top {
        top_keys.push(e.0);
    }
    let mut bottom_keys: Vec<usize> = Vec::new();
    for e in bottom {
        bottom_keys.push(e.0);
    }

    // 5. Product of the values.
    let top_product: usize = top.iter().map(|e| e.0).product();
    let bottom_product: usize = bottom.iter().map(|e| e.0).product();

    println!("Top ID's: {}", top_product);
    println!("Bottom ID's: {}", bottom_product);
}
