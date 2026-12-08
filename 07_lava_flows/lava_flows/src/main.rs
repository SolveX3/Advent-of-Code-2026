use std::fs;
use std::collections::HashMap;

const FILENAME: &str = "map.txt";

enum Indir {
    From(String, (i32, i32)),
    Between(String, String),
}

fn main() {
    //first read in the file, and sort the inputs into direct and indirect references
    let input = fs::read_to_string(FILENAME).expect("failed to read file");
    let mut coords = HashMap::new();
    let mut indirs = Vec::new();

    for line in input.lines() {
        let mut line = line.chars();
        let mut target = String::new();
        while let Some(c) = line.next() {
            if c == ' ' {
                break;
            }
            target.push(c);
        }
        line.next(); //i
        line.next(); //s
        line.next(); //_
        let k = line.next();
        if k == Some('a') {
            //t_
            line.next();
            line.next();

            let mut x = 0;
            while let Some(c) = line.next() {
                if c == ',' {
                    break;
                }
                x *= 10;
                x += c.to_digit(10).unwrap_or(0);
            }

            let mut y = 0;
            while let Some(c) = line.next() {
                y *= 10;
                y += c.to_digit(10).unwrap_or(0);
            }

            coords.insert(target, (x as i32, y as i32));
        }

        else if k == Some('b') {
            //etween_
            for _ in 0..7 {
                line.next();
            }

            let mut ref1 = String::new();
            while let Some(c) = line.next() {
                if c == ' ' {
                    break;
                }
                ref1.push(c);
            }

            //and_
            for _ in 0..4 {
                line.next();
            }

            let mut ref2 = String::new();
            while let Some(c) = line.next() {
                ref2.push(c);
            }

            indirs.push((target, Indir::Between(ref1, ref2)));
        }

        else {
            let mut dx = 0;
            while let Some(c) = line.next() {
                if c == ',' {
                    break;
                }
                dx *= 10;
                dx += c.to_digit(10).unwrap_or(0) as i32;
            }
            if k == Some('-') {
                dx *= -1;
            }

            let sign2 = line.next().unwrap_or('+');
            let mut dy = 0;
            while let Some(c) = line.next() {
                if c == ' ' {
                    break;
                }
                dy *= 10;
                dy += c.to_digit(10).unwrap_or(0) as i32;
            }
            if sign2 == '-' {
                dy *= -1;
            }
            
            //from_
            for _ in 0..5 {
                line.next();
            }

            let mut ref1 = String::new();
            while let Some(c) = line.next() {
                ref1.push(c);
            }
            indirs.push((target, Indir::From(ref1, (dx, dy))));
        }
    }

    let mut counter = 0;
    let limit = indirs.len();
    loop {
        counter += 1;
        let mut delete_buffer = Vec::new();
        println!("indirect references remaining: {}", indirs.len());
        println!("coordinates found: {}", coords.len());
        if indirs.len() == 0 || counter == limit {
            break;
        }
        for i in 0..indirs.len() {
            let (target, reference) = &indirs[i];
            match reference {
                Indir::From(start, (dx, dy)) => {
                    println!("looking for {start}");
                    if coords.contains_key(start) {
                        let x = coords.get(start).unwrap().0 + dx;
                        let y = coords.get(start).unwrap().1 + dy;
                        coords.insert(target.clone(), (x, y));
                        delete_buffer.push(i);
                    }
                },
                Indir::Between(a, b) => {
                    println!("looking for {a} and {b}");
                    if coords.contains_key(a) && coords.contains_key(b) {
                        let x = (coords.get(a).unwrap().0 + coords.get(b).unwrap().0) / 2;
                        let y = (coords.get(a).unwrap().1 + coords.get(b).unwrap().1) / 2;
                        coords.insert(target.clone(), (x, y));
                        delete_buffer.push(i);
                    }
                },
            }
        }
        delete_buffer.sort();
        delete_buffer.reverse(); //make sure this is properly ordered
        for i in delete_buffer {
            indirs.remove(i);
        }
    }

    if coords.contains_key("SHOVEL") {
        let (x, y) = *coords.get("SHOVEL").unwrap();
        println!("the shovel is buried at ({x}, {y})");
    }
}
