use std::fs;

const FILENAME: &str = "password.txt";

fn main() {
    let input = fs::read_to_string(FILENAME).expect("failed to read file");
    let seed = input.lines().nth(0).unwrap()[6..].to_string();
    let start = input.lines().nth(1).unwrap()[16..].parse::<usize>().expect("invalid start position");
    let length = input.lines().nth(2).unwrap()[17..].parse::<usize>().expect("invalid length");

    let mut pass_string = seed;
    let mut i = 1;
    while pass_string.len() < start + length - 1 {
        let extension = pass_string[i-1..2*i-1].chars().rev();
        let extension: String = extension.collect();

        pass_string = pass_string + &extension;
        println!("{pass_string}");
        i += 1;
    }

    let password = pass_string[start-1..start+length-1].to_string();
    println!("the password is {password}");
}
