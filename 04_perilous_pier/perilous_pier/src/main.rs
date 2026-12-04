use std::fs;

fn main() {
    //read in the file
    let input = fs::read_to_string("barcodes_demo.txt").expect("failed to read input");
    let mut length = 0;

    //look at each given barcode
    for barcode in input.lines() {
        'find_length: for modulus in 1..(barcode.len() + 1) {
            let mut program = String::new(); //the program to be fed into the barcode printer
            for residue in 0..modulus {
                let mut inst = '?'; //the current instruction to add to the program
                let mut i = 0;
                for letter in barcode.chars() {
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
    }

    println!("total length of programs: {length}");
}
