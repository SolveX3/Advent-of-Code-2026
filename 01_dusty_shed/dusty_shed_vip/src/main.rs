use std::collections::HashMap;
use std::fs;

fn main() {
    let mut inventory = HashMap::new();
    let input = fs::read_to_string("containers.txt").expect("couldn't read file");

    for item in input.lines() {
        let id = match item.parse::<i32>() {
            Ok(n) => n,
            Err(_) => continue,
        };
        let num = match inventory.get(&id) {
            Some(count) => count,
            None => &0,
        };
        inventory.insert(id, num + 1);
    }

    struct Kvp {
        key: i32,
        value: i32,
    }

    let mut sorted_inventory = Vec::new();
    for (k, v) in inventory.iter() {
        println!("We have {} of item {}", v, k);
        sorted_inventory.push(Kvp{key: *k, value: *v});
    }
    sorted_inventory.sort_by(|a, b| a.value.cmp(&b.value)); //one line removed; easiest vip ever
    println!("least frequent items: {}, {}, and {}", sorted_inventory[0].key, sorted_inventory[1].key, sorted_inventory[2].key);
    println!("final result: {}", sorted_inventory[0].key * sorted_inventory[1].key * sorted_inventory[2].key);
}
