use std::fs;

fn main() {
    //r=0;o=1;y=2;g=3;b=4;v=5
    //hang on, are we playing Candy Land or something

    let program = fs::read_to_string("program.txt").expect("couldn't read file");
    let mut distance = 0;

    for c in program.chars() {
        let residue = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => 0
        };
        distance += 1;
        while distance % 6 != residue {
            distance += 1; //wish Rust had do/while loops
        }
    }

    println!("the robot went {} steps", distance);
}
