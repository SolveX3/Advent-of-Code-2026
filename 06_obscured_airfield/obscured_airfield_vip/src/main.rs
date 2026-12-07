use std::fs;
use std::collections::{HashMap, VecDeque};

const FILE_NAME: &str = "lattice.txt"; //That *snare*, bro; are you joking???
const ALIGNMENT: ((i32, i32), (i32, i32), (i32, i32), u32) = (
    (47, 30),
    (29, 59),
    (56, 35),
    2026
);
/*const ALIGNMENT: ((i32, i32), (i32, i32), (i32, i32), u32) = (
    (11, 20),
    (10, 22),
    (12, 20),
    7
);*/

fn main () {
    println!("reading file");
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


    println!("searching");
    let mut buffer = VecDeque::from([(ALIGNMENT.3, 0)]);
    let mut lattice_taxicab = HashMap::new();
    while let Some((id, distance)) = buffer.pop_front() {
        travel(&lattice, &mut lattice_taxicab, &mut buffer, id, distance);
    }
    let distances = (*lattice_taxicab.get(&1).unwrap(), *lattice_taxicab.get(&2).unwrap(), *lattice_taxicab.get(&3).unwrap());
    println!("{}, {}, {}", distances.0, distances.1, distances.2);

    let circle1 = taxi_circle(ALIGNMENT.0.0, ALIGNMENT.0.1, distances.0);
    let circle2 = taxi_circle(ALIGNMENT.1.0, ALIGNMENT.1.1, distances.1);
    let circle3 = taxi_circle(ALIGNMENT.2.0, ALIGNMENT.2.1, distances.2);

    for i in circle1 {
        for j in &circle2 {
            if *j == i {
                for k in &circle3 {
                    if *k == i {
                        println!("possible location found: ({}, {})", i.0, i.1);
                    }
                }
            }
        }
    } //this isn't guaranteed to return a unique point, but it should be close enough
}

fn travel (map: &HashMap<u32, Vec<u32>>, feed: &mut HashMap<u32, u32>, buffer: &mut VecDeque<(u32, u32)>, id: u32, distance: u32) {
    println!("checking node {id} with distance {distance}");
    if distance as usize > 2 * map.len().isqrt() {
        println!("too far away");
        return;
    }
    if !feed.contains_key(&id) || *feed.get(&id).unwrap() > distance {
        feed.insert(id, distance);
        for i in map.get(&id).unwrap() {
            if !feed.contains_key(&i) || *feed.get(&i).unwrap() >= distance + 1 {
                buffer.push_back((*i, distance + 1));
            }
        }
    }
    else {
        println!("shorter path already found");
    }
}

fn taxi_circle (x: i32, y: i32, r: u32) -> Vec<(i32, i32)> {
    let mut coords = Vec::new();
    let r = r as i32;
    let mut dx = r;
    let mut dy = 0;

    while dy < r {
        coords.push((x + dx, y + dy));
        dx -= 1;
        dy += 1;
    }
    while dx > -r {
        coords.push((x + dx, y + dy));
        dx -= 1;
        dy -= 1;
    }
    while dy > -r {
        coords.push((x + dx, y + dy));
        dx += 1;
        dy -= 1;
    }
    while dx < r {
        coords.push((x + dx, y + dy));
        dx += 1;
        dy += 1;
    }

    return coords;
}

//THAT SNARE — ISN'T EVEN A SNARE —