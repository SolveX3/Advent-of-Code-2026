use std::fs;

fn main() {
    //r=0;o=1;y=2;g=3;b=4;v=5
    //hang on, are we playing Candy Land or something

    let program = fs::read_to_string("program.txt").expect("couldn't read file");
    let mut distance = 0;
    let mut instructions = [0, 0, 0, 0, 0, 0];

    for c in program.chars() {
        let residue = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => continue
        };
        instructions[residue] += 1;
    }

    let mut skipped = 0;
    for i in [0, 5, 4, 3, 2, 1] {
        if instructions[i] == 0 {
            skipped += 1;
        } else {
            distance -= skipped;
            skipped = 1;
            distance += 6 * instructions[i];
        }
    }

    println!("the robot went {} steps", distance);
}
