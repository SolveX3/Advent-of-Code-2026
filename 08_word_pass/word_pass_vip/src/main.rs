use std::fs;

const FILENAME: &str = "password.txt";

fn main() {
    let input = fs::read_to_string(FILENAME).expect("failed to read file");
    let seed = input.lines().nth(0).unwrap()[6..].to_string();
    let start = input.lines().nth(1).unwrap()[16..].parse::<usize>().expect("invalid start position") + 100000000000000;
    let length = input.lines().nth(2).unwrap()[17..].parse::<usize>().expect("invalid length");

    let mut iterations = 1;
    let mut string_length = seed.len();
    while string_length <= start + length - 1 {
        string_length += iterations;
        iterations += 1;
    }
    println!("after {iterations} iterations, the password string reaches length {string_length}");

    
    let mut pass_string = seed;
    let mut i = 1;
    while pass_string.len() < iterations * 2 {
        let extension = pass_string[i-1..2*i-1].chars().rev();
        let extension: String = extension.collect();

        pass_string = pass_string + &extension;
        //println!("{pass_string}");
        i += 1;
    }

    let extension: String = pass_string[iterations-1..2*iterations-1].chars().rev().collect();
    //extension[0] will be the (string_length - iterations)th character, more or less
    //but where does (start) come in?
    //the first character of the string will probably be at about (start - string_length + iterations)

    let password_start = start + iterations - string_length;
    let password = extension[password_start..password_start+length].to_string();
    println!("the password is {password}");
}
