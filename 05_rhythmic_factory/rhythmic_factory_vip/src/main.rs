use std::fs;
use std::collections::HashMap;

enum Button {
    Push(i32), //push a digit to the right of the display
    Times(i32), //multiply the display by a number
    Over(i32), //divide the display by a number
    Swap(char, char), //replace all instances of one digit with another
    Oct, //replace the displayed number with its octal representation
    Pop, //pop a digit from the right of the display
}

fn main() {
    let input = fs::read_to_string("buttons.txt").expect("failed to read file");
    let mut input = input.chars();
    let mut values = HashMap::new();
    let mut buttons = Vec::new();

    //technically i could just type in the input manually since it's so short, but may as well get the computer to interpret it
    while let Some(c) = input.next() {
        if c == '[' {
            let c2 = match input.next() {
                Some(a) => a,
                None => break,
            };
            if c2 >= '0' && c2 <= '9' {
                let c3 = match input.next() {
                    Some(a) => a,
                    None => break,
                };
                if c3 == '-' {
                    input.next(); //i could check to make sure this is the arrowhead >, but i'm not gonna
                    let c4 = match input.next() {
                        Some(a) => a,
                        None => break,
                    };
                    buttons.push(Button::Swap(c2, c4));
                }
                else if c3 == ']' {
                    buttons.push(Button::Push(ctoi(c2)));
                }
                else {
                    let mut number = 10 * ctoi(c2) + ctoi(c3);
                    while let Some(c4) = input.next() {
                        if c4 == ']' {
                            break;
                        }
                        else {
                            number *= 10;
                            number += ctoi(c4);
                        }
                    }
                    buttons.push(Button::Push(number));
                }
            }
            else if c2 == '*' || c2 == '/' {
                let mut number = 0;
                while let Some(c3) = input.next() {
                    if c3 == ']' {
                        break;
                    }
                    else {
                        number *= 10;
                        number += ctoi(c3);
                    }
                }
                if c2 == '*' {
                    buttons.push(Button::Times(number));
                }
                else {
                    buttons.push(Button::Over(number));
                }
            }
            else if c2 == 'o' {
                if input.next() == Some('c') && input.next() == Some('t') && input.next() == Some(']') {
                    buttons.push(Button::Oct);
                }
            }
            else if c2 == 'b' {
                if input.next() == Some('k') && input.next() == Some('s') && input.next() == Some('p') && input.next() == Some(']') {
                    buttons.push(Button::Pop);
                }
            }
        }
    }

    //okay, now to get to this
    values.insert(0, 0);
    press_buttons(&buttons, &mut values, 0, 1);

    let mut sum = 0;
    for i in values {
        println!("took {} presses to reach {}", i.1, i.0);
        sum += i.0;
    }
    println!("the sum of all reached values was {sum}");
}

fn ctoi(c: char) -> i32 {
    c as i32 - '0' as i32
}

fn press_buttons(buttons: &Vec<Button>, value_map: &mut HashMap<i32, i32>, current: i32, depth: i32) {
    for button in buttons {
        let mut current = current;
        match button {
            Button::Push(d) => {
                current *= 10;
                current += d;
            }
            Button::Times(n) => {
                current *= n;
            }
            Button::Over(n) => {
                current /= n;
            }
            Button::Swap(d1, d2) => {
                let old = current.to_string();
                let mut swapped = String::new();
                for c in old.chars() {
                    if c == *d1 {
                        swapped.push(*d2);
                    }
                    else {
                        swapped.push(c);
                    }
                }
                current = swapped.parse().unwrap();
            }
            Button::Oct => {
                let mut decimal = current;
                let mut octal = 0;
                let mut power = 0;
                while decimal > 0 {
                    octal += 10_i32.pow(power) * (decimal % 8);
                    decimal /= 8;
                    power += 1;
                }
                current = octal;
            }
            Button::Pop => {
                current /= 10;
            }
        }

        if current < 10000 && value_map.get(&current) == None {
            value_map.insert(current, std::cmp::min(depth, match value_map.get(&current) {
                Some(n) => *n,
                None => 99999999,
            })); //this looks mildly cursed and also is not necessarily accurate anymore
            press_buttons(buttons, value_map, current, depth + 1);
        }
    }
}
