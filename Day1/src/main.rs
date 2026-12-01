use std::io::prelude::*;
use std::{collections::HashMap, fs::File, io::BufReader};

fn main() -> std::io::Result<()> {
    let mut map: HashMap<u32, u8> = HashMap::new();

    let f = File::open("./input.txt")?;
    let buf = BufReader::new(f);

    for line in buf.lines() {
        let l = line?.parse::<u32>().unwrap();
        if let Some(count) = map.insert(l, 1) {
            let key = map.get_mut(&l).unwrap();
            *key = count + 1;
        }
    }
    let mut v: Vec<(u32, u8)> = Vec::new();
    for (key, val) in map.iter() {
        v.push((*key, *val));
    }
    v.sort_by_key(|a| a.1);
    let mut prod_most_common = 1;
    let mut vals_for_most_common: Vec<&u32> = Vec::new();

    // Most common IDs = Part One
    for i in 1..=3 {
        vals_for_most_common.push(&v[v.len() - i].0);
        prod_most_common *= v[v.len() - i].0;
    }

    let mut prod_least_common = 1;
    let mut vals_for_least_common: Vec<&u32> = Vec::new();

    // Least common IDs = Part Two
    for i in 0..=2 {
        vals_for_least_common.push(&v[i].0);
        prod_least_common *= v[i].0;
    }
    println!(
        "Product of [{:?}] (most common IDs) = {}",
        vals_for_most_common, prod_most_common
    );

    println!(
        "Product of [{:?}] (least common IDs) = {}",
        vals_for_least_common, prod_least_common
    );
    Ok(())
}
