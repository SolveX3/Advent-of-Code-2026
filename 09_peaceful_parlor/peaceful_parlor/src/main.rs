use std::fs;

enum Direction {
    East,
    North,
    West,
    South,
}
use Direction::*;

const FILENAME: &str = "mainboard.txt";

fn main() {
    let input = fs::read_to_string(FILENAME).expect("failed to read file");
    let mut board: Vec<Vec<char>> = Vec::new();
    for row in input.lines() {
        board.push(row.chars().collect());
    }
    let rows = board.len();
    let columns = board[0].len();

    loop {
        let mut traces_found = 0;

        for i in 0..rows {
            for j in 0..columns {
                if board[i][j] == '.' {
                    let choices = [
                        check_direction(&board, i, j, East),
                        check_direction(&board, i, j, North),
                        check_direction(&board, i, j, West),
                        check_direction(&board, i, j, South),
                    ];
                    if (choices[0] == 2 && choices[2] == 2) || (choices[1] == 0 && choices[3] == 0) {
                        board[i][j] = '-';
                        traces_found += 1;
                    }
                    else if (choices[1] == 2 && choices[3] == 2) || (choices[0] == 0 && choices[2] == 0) {
                        board[i][j] = '|';
                        traces_found += 1;
                    }
                    else if (choices[0] == 2 && choices[3] == 2) || (choices[1] == 0 && choices[2] == 0) {
                        board[i][j] = 'F';
                        traces_found += 1;
                    }
                    else if (choices[2] == 2 && choices[3] == 2) || (choices[0] == 0 && choices[1] == 0) {
                        board[i][j] = '7';
                        traces_found += 1;
                    }
                    else if (choices[0] == 2 && choices[1] == 2) || (choices[2] == 0 && choices[3] == 0) {
                        board[i][j] = 'L';
                        traces_found += 1;
                    }
                    else if (choices[1] == 2 && choices[2] == 2) || (choices[0] == 0 && choices[3] == 0) {
                        board[i][j] = 'J';
                        traces_found += 1;
                    }
                }
            }
        }

        if traces_found == 0 {
            break;
        }
    }

    let mut print_time = 0;
    for i in 0..rows {
        for j in 0..columns {
            let value = match board[i][j] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0
            };
            let value = value * (1000 * j + i + 1);
            println!("tile r{i}c{j} takes {value} microseconds");
            print_time += value;
        }
    }

    for row in board {
        println!("{}", row.iter().collect::<String>());
    }

    println!("the board will take at least {print_time} microseconds to print");

    //println!("{board}");
}

fn check_direction(board: &Vec<Vec<char>>, row: usize, column: usize, direction: Direction) -> i8 {
    //0 = can't go there
    //1 = can go there
    //2 = must go there
    match direction {
        North => {
            if row == 0 {
                return 0;
            }
            else {
                return match board[row - 1][column] {
                    '#' => 0,
                    '-' => 0,
                    '|' => 2,
                    'F' => 2,
                    '7' => 2,
                    'L' => 0,
                    'J' => 0,
                    _ => 1
                }
            }
        },
        South => {
            if row == board.len() - 1 {
                return 0;
            }
            else {
                return match board[row + 1][column] {
                    '#' => 0,
                    '-' => 0,
                    '|' => 2,
                    'F' => 0,
                    '7' => 0,
                    'L' => 2,
                    'J' => 2,
                    _ => 1
                }
            }
        },
        East => {
            if column == board[row].len() - 1 {
                return 0;
            }
            else {
                return match board[row][column + 1] {
                    '#' => 0,
                    '-' => 2,
                    '|' => 0,
                    'F' => 0,
                    '7' => 2,
                    'L' => 0,
                    'J' => 2,
                    _ => 1
                }
            }
        },
        West => {
            if column == 0 {
                return 0;
            }
            else {
                return match board[row][column - 1] {
                    '#' => 0,
                    '-' => 2,
                    '|' => 0,
                    'F' => 2,
                    '7' => 0,
                    'L' => 2,
                    'J' => 0,
                    _ => 1
                }
            }
        }
    }
}