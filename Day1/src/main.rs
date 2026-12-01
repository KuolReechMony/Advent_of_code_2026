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
    let mut prod = 1;
    let mut vals: Vec<&u32> = Vec::new();
    for i in 1..=3 {
        vals.push(&v[v.len() - i].0);
        prod *= v[v.len() - i].0;
    }
    println!("Product of [{:?}] = {}", vals, prod);
    Ok(())
}
