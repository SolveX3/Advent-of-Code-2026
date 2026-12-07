use std::fs;
use std::collections::HashMap;

const FILE_NAME: &str = "lattice.txt"; //WHAT EVEN IS THAT SNARE

fn main() {
    let input = fs::read_to_string(FILE_NAME).expect("failed to read file");
    let mut lattice = HashMap::new(); //the undirected graph of all lights

    //interpret the file
    for light in input.lines() {
        let mut current = 0; //the light currently being looked at
        let mut light_iter = light.chars();
        while let Some(c) = light_iter.next() {
            if c == '-' {
                break;
            }
            else if c.is_digit(10) {
                current *= 10;
                current += c.to_digit(10).unwrap(); //we know this will be a digit since we just checked it
            }
        }
        if !lattice.contains_key(&current) {
            lattice.insert(current, Vec::new());
        }

        let mut second = 0;
        let mut c = Some('s');
        while c != None {
            c = light_iter.next();
            if c.unwrap_or(',') == ',' {
                //i think this is a nice elegant way to do this
                lattice.get_mut(&current).unwrap().push(second);
                if lattice.contains_key(&second) {
                    lattice.get_mut(&second).unwrap().push(current);
                }
                else {
                    lattice.insert(second, vec!{current});
                }
                second = 0;
            }
            else if c.unwrap_or('\0').is_digit(10) {
                second *= 10;
                second += c.unwrap_or('\0').to_digit(10).unwrap(); //unwrapping the same thing twice in a row looks really stupid
            }
        }
    }

    //next up is to remove all the lights with two or three edges repeatedly until only one remains
    //don't remove them one by one during the loop, though; put the numbers all in a set and remove them all at once
    while lattice.len() > 1 {
        let mut edges = Vec::new();
        for light in &lattice {
            if light.1.len() != 4 {
                edges.push(*light.0);
            }
        }
        for i in edges {
            let to_update = match lattice.remove(&i) {
                Some(x) => x,
                None => continue,
            };
            for j in to_update {
                match lattice.get_mut(&j) {
                    Some(connections) => {
                        let mut removal_index = 99;
                        for k in 0..connections.len() {
                            if connections[k] == i {
                                removal_index = k;
                            }
                        }
                        if removal_index != 99 {
                            connections.remove(removal_index);
                        }
                    },
                    None => continue,
                }
            }
        }
    }

    for remaining in lattice {
        println!("{}", remaining.0);
    }
}