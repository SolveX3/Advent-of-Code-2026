use std::fs;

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
                //it's more complicated now, so we start by looking at each cell south or southeast of the selected one
                //and then, constructing one side from the two, we build a square off of that
                for dy in 0..(forest.len() - y) {
                    for dx in 1..(forest[y].len() - x) {
                        if forest[y + dy][x + dx] //check the second cell
                            && 0 <= y as isize + dy as isize - dx as isize && forest[y].len() > x + dx + dy //calculate if the third cell exists
                                && forest[y + dy - dx][x + dx + dy] //check the third cell
                            && 0 <= y as isize - dx as isize && forest[y - dx][x + dy] { //calculate if the fourth cell exists, then check it
                                //at long last, we have a square
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    println!("found {count} squares of trees");
}
