/*
--- Day 18: Lavaduct Lagoon ---

Thanks to your efforts, the machine parts factory is one of the first factories
up and running since the lavafall came back. However, to catch up with the large
backlog of parts requests, the factory will also need a large supply of lava for
a while; the Elves have already started creating a large lagoon nearby for this
purpose.

However, they aren't sure the lagoon will be big enough; they've asked you to
take a look at the dig plan (your puzzle input). For example:

R 6 (#70c710)
D 5 (#0dc571)
L 2 (#5713f0)
D 2 (#d2c081)
R 2 (#59c680)
D 2 (#411b91)
L 5 (#8ceee2)
U 2 (#caa173)
L 1 (#1b58a2)
U 2 (#caa171)
R 2 (#7807d2)
U 3 (#a77fa3)
L 2 (#015232)
U 2 (#7a21e3)

The digger starts in a 1 meter cube hole in the ground. They then dig the
specified number of meters up (U), down (D), left (L), or right (R), clearing
full 1 meter cubes as they go. The directions are given as seen from above, so
if "up" were north, then "right" would be east, and so on. Each trench is also
listed with the color that the edge of the trench should be painted as an RGB
hexadecimal color code.

When viewed from above, the above example dig plan would result in the following
loop of trench (#) having been dug out from otherwise ground-level terrain (.):

#######
#.....#
###...#
..#...#
..#...#
###.###
#...#..
##..###
.#....#
.######

At this point, the trench could contain 38 cubic meters of lava. However, this
is just the edge of the lagoon; the next step is to dig out the interior so that
it is one meter deep as well:

#######
#######
#######
..#####
..#####
#######
#####..
#######
.######
.######

Now, the lagoon can contain a much more respectable 62 cubic meters of lava.
While the interior is dug out, the edges are also painted according to the color
codes in the dig plan.

The Elves are concerned the lagoon won't be large enough; if they follow their
dig plan, how many cubic meters of lava could it hold?

--- Part Two ---

The Elves were right to be concerned; the planned lagoon would be much too
small.

After a few minutes, someone realizes what happened; someone swapped the color
and instruction parameters when producing the dig plan. They don't have time to
fix the bug; one of them asks if you can extract the correct instructions from
the hexadecimal codes.

Each hexadecimal code is six hexadecimal digits long. The first five hexadecimal
digits encode the distance in meters as a five-digit hexadecimal number. The
last hexadecimal digit encodes the direction to dig: 0 means R, 1 means D, 2
means L, and 3 means U.

So, in the above example, the hexadecimal codes can be converted into the true
instructions:

    #70c710 = R 461937
    #0dc571 = D 56407
    #5713f0 = R 356671
    #d2c081 = D 863240
    #59c680 = R 367720
    #411b91 = D 266681
    #8ceee2 = L 577262
    #caa173 = U 829975
    #1b58a2 = L 112010
    #caa171 = D 829975
    #7807d2 = L 491645
    #a77fa3 = U 686074
    #015232 = L 5411
    #7a21e3 = U 500254

Digging out this loop and its interior produces a lagoon that can hold an
impressive 952408144115 cubic meters of lava.

Convert the hexadecimal color codes into the correct instructions; if the Elves
follow this new dig plan, how many cubic meters of lava could the lagoon hold?
*/

use std::num::ParseIntError;
use std::{env, error::Error, fs};

use nom::character::complete;
use nom::{
    branch::alt,
    character::complete::{char, hex_digit1, newline, space1},
    combinator::{map, map_res},
    multi::separated_list1,
    sequence::{delimited, preceded, tuple},
    IResult,
};

/*--------------------------- Model -------------------------------------------*/

#[derive(Debug, Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
#[derive(Debug, Clone)]
struct Move {
    direction: Direction,
    distance: usize,
}

#[derive(Debug, Clone)]
struct Coordinate<T> {
    x: T,
    y: T,
}

/*--------------------------- Parsing -----------------------------------------*/

fn parse_direction(input: &str) -> IResult<&str, Direction> {
    alt((
        map(char('R'), |_| Direction::Right),
        map(char('L'), |_| Direction::Left),
        map(char('U'), |_| Direction::Up),
        map(char('D'), |_| Direction::Down),
    ))(input)
}

fn parse_input_normal(input: &str) -> IResult<&str, Vec<Move>> {
    separated_list1(
        newline,
        map(
            tuple((
                parse_direction,
                space1,
                complete::u32,
                space1,
                tuple((char('('), char('#'), hex_digit1, char(')'))),
            )),
            |(direction, _, distance_u32, _, _)| Move {
                direction,
                distance: distance_u32 as usize,
            },
        ),
    )(input)
}

fn parse_bugged_parameter(input: &str) -> IResult<&str, Move> {
    preceded(
        char('#'),
        map_res(hex_digit1, |hex_str: &str| {
            assert!(hex_str.len() == 6);
            let distance = usize::from_str_radix(&hex_str[0..5], 16)?;

            let direction = match &hex_str[5..6] {
                "0" => Direction::Right,
                "1" => Direction::Down,
                "2" => Direction::Left,
                "3" => Direction::Up,
                _ => unreachable!(),
            };

            Ok::<Move, ParseIntError>(Move {
                distance,
                direction,
            })
        }),
    )(input)
}

fn parse_input_bugged(input: &str) -> IResult<&str, Vec<Move>> {
    separated_list1(
        newline,
        map(
            tuple((
                parse_direction,
                space1,
                complete::u32,
                space1,
                delimited(char('('), parse_bugged_parameter, char(')')),
            )),
            |(_, _, _, _, digger_move)| digger_move,
        ),
    )(input)
}

/*--------------------------- Printing ----------------------------------------*/

#[derive(Debug, Clone)]
enum _Ground {
    Trench,
    Empty,
}

fn _minmax<T>(v1: T, v2: T) -> [T; 2]
where
    T: Ord,
{
    if v1 < v2 {
        [v1, v2]
    } else {
        [v2, v1]
    }
}

fn _polygon_to_terrain(polygon: &Vec<Coordinate<isize>>) -> Vec<Vec<_Ground>> {
    let x_shift = isize::abs(polygon.iter().map(|cord| cord.x).min().unwrap());
    let y_shift = isize::abs(polygon.iter().map(|cord| cord.y).min().unwrap());
    let width = polygon.iter().map(|cord| cord.x).max().unwrap() + x_shift + 1;
    let height = polygon.iter().map(|cord| cord.y).max().unwrap() + y_shift + 1;

    let adjusted_polygon: Vec<Coordinate<usize>> = polygon
        .iter()
        .map(|coordinate| Coordinate {
            x: (coordinate.x + x_shift) as usize,
            y: (coordinate.y + y_shift) as usize,
        })
        .collect();

    adjusted_polygon
        .iter()
        .zip(adjusted_polygon.iter().skip(1))
        .fold(
            vec![vec![_Ground::Empty; width as usize]; height as usize],
            |terrain, (prev_coordinate, coordinate)| {
                let [start_x, end_x] = _minmax(prev_coordinate.x, coordinate.x);
                let [start_y, end_y] = _minmax(prev_coordinate.y, coordinate.y);

                (start_x..=end_x).into_iter().fold(terrain, |terrain, x| {
                    (start_y..=end_y)
                        .into_iter()
                        .fold(terrain, |mut terrain, y| {
                            terrain[y as usize][x as usize] = _Ground::Trench;
                            terrain
                        })
                })
            },
        )
}

fn _print_terrain(terrain: &Vec<Vec<_Ground>>) {
    terrain.iter().for_each(|row| {
        row.iter().for_each(|g| match g {
            _Ground::Trench => print!("#"),
            _Ground::Empty => print!("."),
        });

        println!("")
    })
}

/*--------------------------- Helper Functions --------------------------------*/

fn dig_plan_to_polygon(plan: &Vec<Move>) -> Vec<Coordinate<isize>> {
    plan.iter().fold(
        vec![Coordinate { x: 0, y: 0 }],
        |mut polygon, digger_move| {
            let last = polygon.last().unwrap();

            let next_pos = match digger_move.direction {
                Direction::Up => Coordinate {
                    x: last.x,
                    y: last.y - digger_move.distance as isize,
                },
                Direction::Down => Coordinate {
                    x: last.x,
                    y: last.y + digger_move.distance as isize,
                },
                Direction::Right => Coordinate {
                    x: last.x + digger_move.distance as isize,
                    y: last.y,
                },
                Direction::Left => Coordinate {
                    x: last.x - digger_move.distance as isize,
                    y: last.y,
                },
            };

            polygon.push(next_pos);
            polygon
        },
    )
}

// https://en.wikipedia.org/wiki/Shoelace_formula
fn polygon_area_shoelace(points: &Vec<Coordinate<f64>>) -> f64 {
    points
        .iter()
        .zip(points.iter().skip(1).chain([points[0].clone()].iter()))
        .map(|(coord_1, coord_2)| (coord_1.x * coord_2.y) - (coord_2.x * coord_1.y))
        .sum::<f64>()
        / 2.0
}

fn polygon_length(points: &Vec<Coordinate<f64>>) -> f64 {
    points
        .iter()
        .zip(points.iter().skip(1))
        .map(|(a, b)| f64::sqrt(f64::powf(b.x - a.x, 2.0) + f64::powf(b.y - a.y, 2.0)))
        .sum()
}

// https://en.wikipedia.org/wiki/Pick%27s_theorem
fn polygon_area(points: &Vec<Coordinate<isize>>) -> f64 {
    let points_f64: Vec<_> = points
        .iter()
        .map(|coordinate| Coordinate {
            x: coordinate.x as f64,
            y: coordinate.y as f64,
        })
        .collect();

    // TODO: Why is this a +1.0 and not a -1.0 as described on wikipedia?
    polygon_area_shoelace(&points_f64) + (polygon_length(&points_f64) / 2.0) + 1.0
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day18 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, digger_moves) = parse_input_normal(&content).unwrap();
    assert_eq!(rest, "\n");

    let hole_polygon: Vec<_> = dig_plan_to_polygon(&digger_moves);
    println!("Answer Part 1: {:?}", polygon_area(&hole_polygon));

    let (rest, digger_moves) = parse_input_bugged(&content).unwrap();
    assert_eq!(rest, "\n");

    let hole_polygon_large: Vec<_> = dig_plan_to_polygon(&digger_moves);
    println!("Answer Part 2: {:?}", polygon_area(&hole_polygon_large));

    Ok(())
}
