use std::fs;

fn main() {
    //read in and clean the file
    let input = fs::read_to_string("barcodes.txt").expect("failed to read input");
    let mut input2 = String::new();
    for c in input.chars() {
        if c != '\n' {
            input2.push(c);
        }
    }
    let mut length = 0;

    //look at the given barcode
    'find_length: for modulus in 1..(input2.len() + 1) {
        let mut program = String::new(); //the program to be fed into the barcode printer
        for residue in 0..modulus {
            let mut inst = '?'; //the current instruction to add to the program
            let mut i = 0;
            for letter in input2.chars() {
                if i % modulus == residue && letter != '?' {
                    if inst == '?' {
                        inst = letter;
                    }
                    else if letter != inst {
                        continue 'find_length;
                    }
                }
                i += 1;
            }
            program.push(inst);
        }
        println!("solution found: {program}");
        length += program.len();
        break;
    }

    println!("length of program: {length}");
}
