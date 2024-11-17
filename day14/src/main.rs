/*
--- Day 14: Parabolic Reflector Dish ---

You reach the place where all of the mirrors were pointing: a massive parabolic
reflector dish attached to the side of another large mountain.

The dish is made up of many small mirrors, but while the mirrors themselves are
roughly in the shape of a parabolic reflector dish, each individual mirror seems
to be pointing in slightly the wrong direction. If the dish is meant to focus
light, all it's doing right now is sending it in a vague direction.

This system must be what provides the energy for the lava! If you focus the
reflector dish, maybe you can go where it's pointing and use the light to fix
the lava production.

Upon closer inspection, the individual mirrors each appear to be connected via
an elaborate system of ropes and pulleys to a large metal platform below the
dish. The platform is covered in large rocks of various shapes. Depending on
their position, the weight of the rocks deforms the platform, and the shape of
the platform controls which ropes move and ultimately the focus of the dish.

In short: if you move the rocks, you can focus the dish. The platform even has a
control panel on the side that lets you tilt it in one of four directions! The
rounded rocks (O) will roll when the platform is tilted, while the cube-shaped
rocks (#) will stay in place. You note the positions of all of the empty spaces
(.) and rocks (your puzzle input). For example:

O....#....
O.OO#....#
.....##...
OO.#O....O
.O.....O#.
O.#..O.#.#
..O..#O..O
.......O..
#....###..
#OO..#....

Start by tilting the lever so all of the rocks will slide north as far as they will go:

OOOO.#.O..
OO..#....#
OO..O##..O
O..#.OO...
........#.
..#....#.#
..O..#.O.O
..O.......
#....###..
#....#....

You notice that the support beams along the north side of the platform are
damaged; to ensure the platform doesn't collapse, you should calculate the total
load on the north support beams.

The amount of load caused by a single rounded rock (O) is equal to the number of
rows from the rock to the south edge of the platform, including the row the rock
is on. (Cube-shaped rocks (#) don't contribute to load.) So, the amount of load
caused by each rock in each row is as follows:

OOOO.#.O.. 10
OO..#....#  9
OO..O##..O  8
O..#.OO...  7
........#.  6
..#....#.#  5
..O..#.O.O  4
..O.......  3
#....###..  2
#....#....  1

The total load is the sum of the load caused by all of the rounded rocks. In
this example, the total load is 136.

Tilt the platform so that the rounded rocks all roll north. Afterward, what is
the total load on the north support beams?

--- Part Two ---

The parabolic reflector dish deforms, but not in a way that focuses the beam. To
do that, you'll need to move the rocks to the edges of the platform.
Fortunately, a button on the side of the control panel labeled "spin cycle"
attempts to do just that!

Each cycle tilts the platform four times so that the rounded rocks roll north,
then west, then south, then east. After each tilt, the rounded rocks roll as far
as they can before the platform tilts in the next direction. After one cycle,
the platform will have finished rolling the rounded rocks in those four
directions in that order.

Here's what happens in the example above after each of the first few cycles:

After 1 cycle:
.....#....
....#...O#
...OO##...
.OO#......
.....OOO#.
.O#...O#.#
....O#....
......OOOO
#...O###..
#..OO#....

After 2 cycles:
.....#....
....#...O#
.....##...
..O#......
.....OOO#.
.O#...O#.#
....O#...O
.......OOO
#..OO###..
#.OOO#...O

After 3 cycles:
.....#....
....#...O#
.....##...
..O#......
.....OOO#.
.O#...O#.#
....O#...O
.......OOO
#...O###.O
#.OOO#...O

This process should work if you leave it running long enough, but you're still
worried about the north support beams. To make sure they'll survive for a while,
you need to calculate the total load on the north support beams after 1000000000
cycles.

In the above example, after 1000000000 cycles, the total load on the north
support beams is 64.

Run the spin cycle for 1000000000 cycles. Afterward, what is the total load on
the north support beams?


*/

use std::{env, error::Error, fs};

use nom::{
    branch::alt,
    character::complete::{char, newline},
    combinator::map,
    multi::{many1, separated_list1},
    IResult,
};

/*--------------------------- Parsing -----------------------------------------*/

#[derive(Debug, Clone, PartialEq)]
enum Ground {
    RoundRock,
    SquareRock,
    Empty,
}

fn parse_input(input: &str) -> IResult<&str, Vec<Vec<Ground>>> {
    separated_list1(
        newline,
        many1(alt((
            map(char('O'), |_| Ground::RoundRock),
            map(char('#'), |_| Ground::SquareRock),
            map(char('.'), |_| Ground::Empty),
        ))),
    )(input)
}

/*--------------------------- Printing ----------------------------------------*/

fn _print_platform(platform: &Vec<Vec<Ground>>) {
    platform.iter().for_each(|row| {
        row.iter().for_each(|ground| {
            match ground {
                Ground::RoundRock => print!("O"),
                Ground::SquareRock => print!("#"),
                Ground::Empty => print!("."),
            };
        });
        print!("\n");
    })
}

/*--------------------------- Helper Functions --------------------------------*/

fn row_shift_west(row: Vec<Ground>) -> Vec<Ground> {
    // go through all positions in the row

    // if the current position is empty
    // -> find the next occurance of a round and a square block
    // -> if round block before square block
    //    -> swap current block with round block
    // -> else do nothing

    (0..row.len())
        .into_iter()
        .fold(row, |mut acc, pos| match acc[pos] {
            Ground::RoundRock | Ground::SquareRock => acc,
            Ground::Empty => {
                let next_round_pos_opt = acc.iter().skip(pos).position(|x| *x == Ground::RoundRock);
                let next_square_pos_opt =
                    acc.iter().skip(pos).position(|x| *x == Ground::SquareRock);

                match (next_round_pos_opt, next_square_pos_opt) {
                    (Some(next_round_pos), None) => acc.swap(pos, next_round_pos + pos),
                    (Some(next_round_pos), Some(next_square_pos))
                        if next_round_pos < next_square_pos =>
                    {
                        acc.swap(pos, next_round_pos + pos)
                    }
                    _ => (),
                };
                acc
            }
        })
}

fn shift_rocks_west(grid: Vec<Vec<Ground>>) -> Vec<Vec<Ground>> {
    grid.into_iter().map(|row| row_shift_west(row)).collect()
}

fn turn_clockwise(pattern: Vec<Vec<Ground>>) -> Vec<Vec<Ground>> {
    assert!(pattern.iter().all(|row| row.len() == pattern[0].len()));

    (0..pattern[0].len())
        .into_iter()
        .map(|column| {
            (0..pattern.len())
                .into_iter()
                .rev()
                .map(|row| pattern[row][column].clone())
                .collect()
        })
        .collect()
}

fn turn_counterclockwise(pattern: Vec<Vec<Ground>>) -> Vec<Vec<Ground>> {
    assert!(pattern.iter().all(|row| row.len() == pattern[0].len()));

    (0..pattern[0].len())
        .into_iter()
        .rev()
        .map(|column| {
            (0..pattern.len())
                .into_iter()
                .map(|row| pattern[row][column].clone())
                .collect()
        })
        .collect()
}

fn shift_rocks_north(grid: Vec<Vec<Ground>>) -> Vec<Vec<Ground>> {
    turn_clockwise(shift_rocks_west(turn_counterclockwise(grid.clone())))
}

fn shift_rocks_east(grid: Vec<Vec<Ground>>) -> Vec<Vec<Ground>> {
    turn_counterclockwise(turn_counterclockwise(shift_rocks_west(turn_counterclockwise(turn_counterclockwise(grid.clone())))))
}

fn shift_rocks_south(grid: Vec<Vec<Ground>>) -> Vec<Vec<Ground>> {
    turn_counterclockwise(shift_rocks_west(turn_clockwise(grid.clone())))
}



/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day14 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, input) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    // shift rocks north
    let shifted_north = shift_rocks_north(input.clone());

    // calculate the load on the northern beams
    let total_load_north: usize = shifted_north
        .into_iter()
        .rev()
        .enumerate()
        .map(|(weight, row)| {
            let num_rocks: usize = row
                .into_iter()
                .filter(|ground| *ground == Ground::RoundRock)
                .count();
            num_rocks * (weight + 1)
        })
        .sum();

    println!("Answer Part 1: {:?}", total_load_north);


    let max_cicles = 1000000000;
    let mut platform = input.clone();
    let mut cicle = Vec::new();

    // repeat until the first cicle is found
    loop {
        platform = shift_rocks_north(platform);
        platform = shift_rocks_west(platform);
        platform = shift_rocks_south(platform);
        platform = shift_rocks_east(platform);

        if cicle.iter().any(|x| *x == platform) {
            break;
        }
        cicle.push(platform.clone());
    }

    // calculate the remaining circles after discarding all repetitions
    let repetition_len = cicle.len() - cicle.iter().position(|x| *x == platform).unwrap();
    let done_cicles = cicle.len() + 1;
    let skipped_repetitions = (max_cicles - done_cicles) / repetition_len;
    let skipped_cicles = skipped_repetitions * repetition_len ;
    let remaining_cicles = max_cicles - (skipped_cicles + done_cicles);

    // do the remaining circles
    for _ in 0..remaining_cicles {
        platform = shift_rocks_north(platform);
        platform = shift_rocks_west(platform);
        platform = shift_rocks_south(platform);
        platform = shift_rocks_east(platform);
    }

    // calculate the load on the northern beams
    let total_load_north_after_cicles: usize = platform
        .into_iter()
        .rev()
        .enumerate()
        .map(|(weight, row)| {
            let num_rocks: usize = row
                .into_iter()
                .filter(|ground| *ground == Ground::RoundRock)
                .count();
            num_rocks * (weight + 1)
        })
        .sum();

    println!("Answer Part 2: {:?}", total_load_north_after_cicles);

    Ok(())
}
