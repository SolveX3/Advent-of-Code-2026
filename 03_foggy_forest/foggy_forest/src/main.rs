use std::fs;
use std::cmp;

fn main() {
    //read and interpret the file
    let input = fs::read_to_string("trees.txt").expect("failed to read file");
    let mut forest = Vec::new();
    for row in input.lines() {
        let mut r = Vec::new();
        for plot in row.chars() {
            if plot == '#' {
                r.push(true);
            } else {
                r.push(false);
            }
        }
        forest.push(r);
    }

    let mut count = 0; //counts the number of squares
    for y in 0..forest.len() { //so, turns out you don't need to delineate a range
        for x in 0..forest[y].len() {
            //check each cell and see if it has a tree
            if forest[y][x] {
                //if there's a tree, look for every possible square that tree could be the top left corner of
                for s in 1..cmp::min(forest.len() - y, forest[y].len() - x) {
                    if forest[y][x + s] && forest[y + s][x] && forest[y + s][x + s] {
                        count += 1;
                    }
                }
            }
        }
    }

    println!("found {count} squares of trees");
}
