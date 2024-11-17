/*
--- Day 3: Gear Ratios ---

You and the Elf eventually reach a gondola lift station; he says the gondola
lift will take you up to the water source, but this is as far as he can bring
you. You go inside.

It doesn't take long to find the gondolas, but there seems to be a problem:
they're not moving.

"Aaah!"

You turn around to see a slightly-greasy Elf with a wrench and a look of
surprise. "Sorry, I wasn't expecting anyone! The gondola lift isn't working
right now; it'll still be a while before I can fix it." You offer to help.

The engineer explains that an engine part seems to be missing from the engine,
but nobody can figure out which one. If you can add up all the part numbers in
the engine schematic, it should be easy to work out which part is missing.

The engine schematic (your puzzle input) consists of a visual representation of
the engine. There are lots of numbers and symbols you don't really understand,
but apparently any number adjacent to a symbol, even diagonally, is a "part
number" and should be included in your sum. (Periods (.) do not count as a
symbol.)

Here is an example engine schematic:

467..114..
...*......
..35..633.
......#...
617*......
.....+.58.
..592.....
......755.
...$.*....
.664.598..

In this schematic, two numbers are not part numbers because they are not
adjacent to a symbol: 114 (top right) and 58 (middle right). Every other number
is adjacent to a symbol and so is a part number; their sum is 4361.

Of course, the actual engine schematic is much larger. What is the sum of all of
the part numbers in the engine schematic?

--- Part Two ---

The engineer finds the missing part and installs it in the engine! As the engine
springs to life, you jump in the closest gondola, finally ready to ascend to the
water source.

You don't seem to be going very fast, though. Maybe something is still wrong?
Fortunately, the gondola has a phone labeled "help", so you pick it up and the
engineer answers.

Before you can explain the situation, she suggests that you look out the window.
There stands the engineer, holding a phone in one hand and waving with the
other. You're going so slowly that you haven't even left the station. You exit
the gondola.

The missing part wasn't the only issue - one of the gears in the engine is
wrong. A gear is any * symbol that is adjacent to exactly two part numbers. Its
gear ratio is the result of multiplying those two numbers together.

This time, you need to find the gear ratio of every gear and add them all up so
that the engineer can figure out which gear needs to be replaced.

Consider the same engine schematic again:

467..114..
...*......
..35..633.
......#...
617*......
.....+.58.
..592.....
......755.
...$.*....
.664.598..

In this schematic, there are two gears. The first is in the top left; it has
part numbers 467 and 35, so its gear ratio is 16345. The second gear is in the
lower right; its gear ratio is 451490. (The * adjacent to 617 is not a gear
because it is only adjacent to one part number.) Adding up all of the gear
ratios produces 467835.

What is the sum of all of the gear ratios in your engine schematic?
*/

use std::env;
use std::fs;

use itertools::Itertools;

#[derive(Debug, Clone, PartialEq)]
struct Cell {
    symbol: char,
    delete: bool,
    gear_position: Option<(usize, usize)>,
}

fn matrix_apply_kernel<T, F>(matrix: &Vec<Vec<T>>, kernel: &F) -> Vec<Vec<T>>
where
    T: std::fmt::Debug + Clone,
    F: Fn(&T, Vec<&T>) -> T,
{
    (0..(matrix.len() as i32))
        .map(|i| {
            (0..(matrix[0].len() as i32))
                .map(move |j| {
                    let neighbours = vec![
                        (i - 1, j - 1),
                        (i, j - 1),
                        (i + 1, j - 1),
                        (i - 1, j),
                        (i + 1, j),
                        (i - 1, j + 1),
                        (i, j + 1),
                        (i + 1, j + 1),
                    ]
                    .drain(..)
                    .filter(|(x, y)| {
                        0 <= *x
                            && *x < matrix.len() as i32
                            && 0 <= *y
                            && *y < matrix[0].len() as i32
                    })
                    .map(|(x, y)| &matrix[x as usize][y as usize])
                    .collect();

                    kernel(&matrix[i as usize][j as usize], neighbours)
                })
                .collect::<Vec<T>>()
        })
        .collect::<Vec<Vec<T>>>()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day03 FILE");

    let contents = fs::read_to_string(&args[1])?;

    // parse the file into a matrix of cells
    let schematic: Vec<Vec<Cell>> = contents
        .lines()
        .enumerate()
        .map(|(pos_x, line)| {
            line.chars()
                .enumerate()
                .map(|(pos_y, symbol)| match symbol {
                    '0'..='9' => Cell {
                        symbol,
                        delete: true,
                        gear_position: None,
                    },
                    '.' => Cell {
                        symbol,
                        delete: true,
                        gear_position: None,
                    },
                    '*' => Cell {
                        symbol,
                        delete: false,
                        gear_position: Some((pos_x, pos_y)),
                    },
                    _ => Cell {
                        symbol,
                        delete: false,
                        gear_position: None,
                    },
                })
                .collect::<Vec<Cell>>()
        })
        .filter(|line| !line.is_empty())
        .collect();

    // This could be implemented as a fixpoint algorithm. However 5 iterations
    // suffice for all cases that appear in the input.
    let mut schematic_with_only_partnumbers = schematic.clone();
    for _ in 0..5 {
        schematic_with_only_partnumbers =
            matrix_apply_kernel(&schematic_with_only_partnumbers, &|cell: &Cell,
                                                                    neighbours: Vec<
                &Cell,
            >| {
                // if any neighbour is not deleted (i.e. because its a part or a
                // part number) also do not delete this cell.
                if cell.symbol != '.' && neighbours.iter().any(|neighbour| !neighbour.delete) {
                    Cell {
                        symbol: cell.symbol,
                        delete: false,
                        gear_position: None,
                    }
                } else {
                    cell.clone()
                }
            });
    }

    // Code for debugging.
    //
    // for line in &schematic_with_only_partnumbers {
    //     print!("[");
    //     for cell in line {
    //         if cell.symbol != '.' && !cell.delete {
    //             print!("{}o ", cell.symbol)
    //         }
    //         if cell.symbol != '.' && cell.delete {
    //             print!("{}x ", cell.symbol)
    //         }
    //     }
    //     println!("]");
    // }

    let partnumbers: Vec<Vec<u32>> = schematic_with_only_partnumbers
        .iter()
        .map(|row| {
            let mut numbers: Vec<u32> = vec![];
            let mut current_number = String::new();

            for cell in row {
                if cell.symbol.is_ascii_digit() && !cell.delete {
                    current_number += &cell.symbol.to_string();
                }
                if !current_number.is_empty() && (!cell.symbol.is_ascii_digit() || cell.delete) {
                    numbers.push(current_number.parse::<u32>().unwrap());
                    current_number = String::new()
                }
            }

            if !current_number.is_empty() {
                numbers.push(current_number.parse::<u32>().unwrap());
            }

            numbers
        })
        .collect();

    // Code for debugging.
    //
    // for line in &partnumbers {
    //     print!("[");
    //     for number in line {
    //         print!("{}, ", number);
    //     }
    //     println!("]");
    // }

    let sum_partnumbers: u32 = partnumbers
        .into_iter()
        .reduce(move |mut x, mut y| {
            x.append(&mut y);
            x
        })
        .unwrap()
        .into_iter()
        .sum();

    println!("Answer Part 1: {}", sum_partnumbers);

    // This could be implemented as a fixpoint algorithm. However 10 iterations
    // suffice for all cases that appear in the input.
    let mut schematic_with_gear_position = schematic;
    for _ in 0..10 {
        schematic_with_gear_position = matrix_apply_kernel(
            &schematic_with_gear_position,
            &|cell: &Cell, neighbours: Vec<&Cell>| {
                let gear_positions: Vec<(usize, usize)> = neighbours
                    .iter()
                    .filter_map(|neighbour| neighbour.gear_position)
                    .collect();

                if cell.symbol.is_ascii_digit() && !gear_positions.is_empty() {
                    Cell {
                        symbol: cell.symbol,
                        delete: false,
                        gear_position: Some(gear_positions[0]),
                    }
                } else {
                    cell.clone()
                }
            },
        );
    }

    let gear_numbers_with_imposters: Vec<((usize, usize), u64)> = schematic_with_gear_position
        .iter()
        .map(|row| {
            let mut gears: Vec<((usize, usize), u64)> = vec![];
            let mut current_number = String::new();
            let mut current_gear_position = (0, 0);

            for cell in row {
                match (cell.gear_position, cell.symbol.is_ascii_digit()) {
                    (Some(gear_position), true) => {
                        current_number += &cell.symbol.to_string();
                        current_gear_position = gear_position;
                    }
                    (None, _) | (Some(_), false) if !current_number.is_empty() => {
                        gears.push((
                            current_gear_position,
                            current_number.parse::<u64>().unwrap(),
                        ));
                        current_number = String::new();
                        current_gear_position = (0, 0);
                    }
                    _ => (),
                };
            }
            if !current_number.is_empty() {
                gears.push((
                    current_gear_position,
                    current_number.parse::<u64>().unwrap(),
                ));
            }
            gears
        })
        .flatten()
        .sorted()
        .collect();

    let gear_numbers: Vec<((usize, usize), u64)> = gear_numbers_with_imposters
        .iter()
        .filter(|(lhs_pos, _)| {
            let gear_numbers_this_gear: Vec<((usize, usize), u64)> = gear_numbers_with_imposters
                .iter()
                .filter(|(rhs_pos, _)| lhs_pos == rhs_pos)
                .map(|x| x.clone())
                .collect();
            gear_numbers_this_gear.len() == 2
        })
        .map(|x| x.clone())
        .collect();

    let gear_ratios: Vec<u64> = gear_numbers
        .chunks(2)
        .map(|x| {
            x.into_iter()
                .map(|(gear_pos, gear_value)| {
                    assert_eq!(gear_pos, &x[0].0);
                    gear_value
                })
                .product::<u64>()
        })
        .collect();

    let sum_gear_ratios: u64 = gear_ratios.iter().sum();

    println!("Answer Part 2: {}", sum_gear_ratios);

    Ok(())
}
