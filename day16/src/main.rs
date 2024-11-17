/*
--- Day 16: The Floor Will Be Lava ---

With the beam of light completely focused somewhere, the reindeer leads you
deeper still into the Lava Production Facility. At some point, you realize that
the steel facility walls have been replaced with cave, and the doorways are just
cave, and the floor is cave, and you're pretty sure this is actually just a
giant cave.

Finally, as you approach what must be the heart of the mountain, you see a
bright light in a cavern up ahead. There, you discover that the beam of light
you so carefully focused is emerging from the cavern wall closest to the
facility and pouring all of its energy into a contraption on the opposite side.

Upon closer inspection, the contraption appears to be a flat, two-dimensional
square grid containing empty space (.), mirrors (/ and \), and splitters (| and
-).

The contraption is aligned so that most of the beam bounces around the grid, but
each tile on the grid converts some of the beam's light into heat to melt the
rock in the cavern.

You note the layout of the contraption (your puzzle input). For example:

.|...\....
|.-.\.....
.....|-...
........|.
..........
.........\
..../.\\..
.-.-/..|..
.|....-|.\
..//.|....

The beam enters in the top-left corner from the left and heading to the right.
Then, its behavior depends on what it encounters as it moves:

- If the beam encounters empty space (.), it continues in the same direction.
- If the beam encounters a mirror (/ or \), the beam is reflected 90 degrees
  depending on the angle of the mirror. For instance, a rightward-moving beam
  that encounters a / mirror would continue upward in the mirror's column, while
  a rightward-moving beam that encounters a \ mirror would continue downward
  from the mirror's column.
- If the beam encounters the pointy end of a splitter (| or -), the beam passes
  through the splitter as if the splitter were empty space. For instance, a
  rightward-moving beam that encounters a - splitter would continue in the same
  direction.
- If the beam encounters the flat side of a splitter (| or -), the beam is split
  into two beams going in each of the two directions the splitter's pointy ends
  are pointing. For instance, a rightward-moving beam that encounters a |
  splitter would split into two beams: one that continues upward from the
  splitter's column and one that continues downward from the splitter's column.

A tile is energized if that tile has at least one beam pass through it, reflect
in it, or split in it.

In the above example, here is how the beam of light bounces around the
contraption:

>|<<<\....
|v-.\^....
.v...|->>>
.v...v^.|.
.v...v^...
.v...v^..\
.v../2\\..
<->-/vv|..
.|<<<2-|.\
.v//.|.v..

Beams are only shown on empty tiles; arrows indicate the direction of the beams.
If a tile contains beams moving in multiple directions, the number of distinct
directions is shown instead. Here is the same diagram but instead only showing
whether a tile is energized (#) or not (.):

######....
.#...#....
.#...#####
.#...##...
.#...##...
.#...##...
.#..####..
########..
.#######..
.#...#.#..

Ultimately, in this example, 46 tiles become energized.

The light isn't energizing enough tiles to produce lava; to debug the
contraption, you need to start by analyzing the current situation. With the beam
starting in the top-left heading right, how many tiles end up being energized?

--- Part Two ---

As you try to work out what might be wrong, the reindeer tugs on your shirt and
leads you to a nearby control panel. There, a collection of buttons lets you
align the contraption so that the beam enters from any edge tile and heading
away from that edge. (You can choose either of two directions for the beam if it
starts on a corner; for instance, if the beam starts in the bottom-right corner,
it can start heading either left or upward.)

So, the beam could start on any tile in the top row (heading downward), any tile
in the bottom row (heading upward), any tile in the leftmost column (heading
right), or any tile in the rightmost column (heading left). To produce lava, you
need to find the configuration that energizes as many tiles as possible.

In the above example, this can be achieved by starting the beam in the fourth
tile from the left in the top row:

.|<2<\....
|v-v\^....
.v.v.|->>>
.v.v.v^.|.
.v.v.v^...
.v.v.v^..\
.v.v/2\\..
<-2-/vv|..
.|<<<2-|.\
.v//.|.v..

Using this configuration, 51 tiles are energized:

.#####....
.#.#.#....
.#.#.#####
.#.#.##...
.#.#.##...
.#.#.##...
.#.#####..
########..
.#######..
.#...#.#..

Find the initial beam configuration that energizes the largest number of tiles;
how many tiles are energized in that configuration?
*/

use std::{env, error::Error, fs, iter};

use std::collections::HashSet;

use nom::{
    branch::alt,
    character::complete::{char, newline},
    combinator::map,
    multi::{many1, separated_list1},
    IResult,
};

use itertools::izip;

use rayon::prelude::*;

/*--------------------------- Parsing -----------------------------------------*/

#[derive(Debug, Copy, Clone)]
enum Kind {
    Empty,
    MirrorToUp,
    MirrorToDown,
    SplitHorizontal,
    SplitVertical,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Beam {
    Right,
    Left,
    Up,
    Down,
}

#[derive(Debug, Clone)]
struct Space {
    kind: Kind,
    beams: HashSet<Beam>,
    input_beam: Option<Beam>,
}

impl Space {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            beams: HashSet::new(),
            input_beam: None,
        }
    }
}

fn parse_input(input: &str) -> IResult<&str, Vec<Vec<Space>>> {
    separated_list1(
        newline,
        many1(alt((
            map(char('.'), |_| Space::new(Kind::Empty)),
            map(char('|'), |_| Space::new(Kind::SplitHorizontal)),
            map(char('-'), |_| Space::new(Kind::SplitVertical)),
            map(char('/'), |_| Space::new(Kind::MirrorToUp)),
            map(char('\\'), |_| Space::new(Kind::MirrorToDown)),
        ))),
    )(input)
}

/*--------------------------- Printing ----------------------------------------*/

fn show_energized(grid: &Vec<Vec<Space>>) -> String {
    grid.iter()
        .map(|row| {
            row.iter()
                .map(|cell| if cell.beams.is_empty() { "." } else { "#" })
                .collect::<String>()
        })
        .fold(String::new(), |acc, row_string| acc + "\n" + &row_string)
}

fn show_grid(grid: &Vec<Vec<Space>>) -> String {
    grid.iter()
        .map(|row| {
            row.iter()
                .map(|cell| match cell.kind {
                    Kind::Empty => ".",
                    Kind::SplitHorizontal => "|",
                    Kind::SplitVertical => "-",
                    Kind::MirrorToUp => "/",
                    Kind::MirrorToDown => "\\",
                })
                .collect::<String>()
        })
        .fold(String::new(), |acc, row_string| acc + "\n" + &row_string)
}

/*--------------------------- Iteration Functions -----------------------------*/

fn matrix_apply_kernel<T, F>(matrix: &Vec<Vec<T>>, kernel: &F) -> (Vec<Vec<T>>, bool)
where
    T: std::fmt::Debug + Clone,
    F: Fn(&T, Option<T>, Option<T>, Option<T>, Option<T>) -> Option<T>,
{
    (0..(matrix.len() as i32)).fold((Vec::new(), false), |(mut new_matrix, updated), i| {
        let (new_row, row_updated) = (0..(matrix[0].len() as i32)).fold(
            (Vec::new(), false),
            move |(mut new_row, updated), j| {
                let north = if 0 <= (i - 1) {
                    Some(matrix[(i - 1) as usize][j as usize].clone())
                } else {
                    None
                };
                let east = if ((j + 1) as usize) < matrix[0].len() {
                    Some(matrix[(i) as usize][(j + 1) as usize].clone())
                } else {
                    None
                };
                let south = if ((i + 1) as usize) < matrix.len() {
                    Some(matrix[(i + 1) as usize][(j) as usize].clone())
                } else {
                    None
                };
                let west = if 0 <= (j - 1) {
                    Some(matrix[(i) as usize][(j - 1) as usize].clone())
                } else {
                    None
                };

                if let Some(new_node) =
                    kernel(&matrix[i as usize][j as usize], north, east, south, west)
                {
                    new_row.push(new_node);
                    (new_row, true)
                } else {
                    new_row.push(matrix[i as usize][j as usize].clone());
                    (new_row, updated)
                }
            },
        );
        new_matrix.push(new_row);
        (new_matrix, row_updated || updated)
    })
}

/*--------------------------- Helper Functions --------------------------------*/

fn update(direction_opt: Option<Space>, from: Beam, to: Vec<Beam>) -> Vec<Beam> {
    direction_opt
        .into_iter()
        .flat_map(|direction| {
            direction
                .beams
                .into_iter()
                .filter_map(|beam| if beam == from { Some(to.clone()) } else { None })
                .flatten()
                .collect::<Vec<_>>()
        })
        .collect()
}

fn transfer_light(mut matrix: Vec<Vec<Space>>) -> Vec<Vec<Space>> {
    let mut no_fixpoint = true;

    while no_fixpoint {
        (matrix, no_fixpoint) = matrix_apply_kernel(
            &matrix,
            &|cell, north_opt, east_opt, south_opt, west_opt| {
                // if node has input beam, insert according neighbour
                let input_cell = |direction| {
                    Some(Space {
                        kind: Kind::Empty,
                        beams: HashSet::from([direction]),
                        input_beam: None,
                    })
                };
                let (north_opt, east_opt, south_opt, west_opt) = match cell.input_beam {
                    Some(Beam::Right) => (north_opt, east_opt, south_opt, input_cell(Beam::Right)),
                    Some(Beam::Left) => (north_opt, input_cell(Beam::Left), south_opt, west_opt),
                    Some(Beam::Up) => (north_opt, east_opt, input_cell(Beam::Up), west_opt),
                    Some(Beam::Down) => (input_cell(Beam::Down), east_opt, south_opt, west_opt),
                    None => (north_opt, east_opt, south_opt, west_opt),
                };

                let new_beams: Vec<Vec<Beam>> = match cell.kind {
                    // If the beam encounters empty space (.), it continues in
                    // the same direction.
                    Kind::Empty => vec![
                        update(north_opt, Beam::Down, vec![Beam::Down]),
                        update(east_opt, Beam::Left, vec![Beam::Left]),
                        update(south_opt, Beam::Up, vec![Beam::Up]),
                        update(west_opt, Beam::Right, vec![Beam::Right]),
                    ],
                    // If the beam encounters a mirror (/ or \), the beam is
                    // reflected 90 degrees depending on the angle of the
                    // mirror. For instance, a rightward-moving beam that
                    // encounters a / mirror would continue upward in the
                    // mirror's column, while a rightward-moving beam that
                    // encounters a \ mirror would continue downward from the
                    // mirror's column.
                    Kind::MirrorToDown => vec![
                        update(north_opt, Beam::Down, vec![Beam::Right]),
                        update(east_opt, Beam::Left, vec![Beam::Up]),
                        update(south_opt, Beam::Up, vec![Beam::Left]),
                        update(west_opt, Beam::Right, vec![Beam::Down]),
                    ],
                    Kind::MirrorToUp => vec![
                        update(north_opt, Beam::Down, vec![Beam::Left]),
                        update(east_opt, Beam::Left, vec![Beam::Down]),
                        update(south_opt, Beam::Up, vec![Beam::Right]),
                        update(west_opt, Beam::Right, vec![Beam::Up]),
                    ],
                    // If the beam encounters the pointy end of a splitter (| or
                    // -), the beam passes through the splitter as if the
                    // splitter were empty space. For instance, a
                    // rightward-moving beam that encounters a - splitter would
                    // continue in the same direction.
                    //
                    // If the beam encounters the flat side of a splitter (| or
                    // -), the beam is split into two beams going in each of the
                    // two directions the splitter's pointy ends are pointing.
                    // For instance, a rightward-moving beam that encounters a |
                    // splitter would split into two beams: one that continues
                    // upward from the splitter's column and one that continues
                    // downward from the splitter's column.
                    Kind::SplitHorizontal => vec![
                        update(north_opt, Beam::Down, vec![Beam::Down]),
                        update(east_opt, Beam::Left, vec![Beam::Up, Beam::Down]),
                        update(south_opt, Beam::Up, vec![Beam::Up]),
                        update(west_opt, Beam::Right, vec![Beam::Up, Beam::Down]),
                    ],
                    Kind::SplitVertical => vec![
                        update(north_opt, Beam::Down, vec![Beam::Left, Beam::Right]),
                        update(east_opt, Beam::Left, vec![Beam::Left]),
                        update(south_opt, Beam::Up, vec![Beam::Left, Beam::Right]),
                        update(west_opt, Beam::Right, vec![Beam::Right]),
                    ],
                };

                // append beams and remove duplicates
                let beams: HashSet<_> = cell
                    .beams
                    .clone()
                    .into_iter()
                    .chain(new_beams.into_iter().flatten())
                    .collect();

                if cell.beams != beams {
                    Some(Space { beams, ..*cell })
                } else {
                    None
                }
            },
        );
    }

    matrix
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day16 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, input) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    // light enters on the top left corner
    let mut input_task_1 = input.clone();
    input_task_1[0][0] = Space {
        input_beam: Some(Beam::Right),
        ..(input_task_1[0][0].clone())
    };

    println!("{}", show_grid(&input_task_1));
    println!("--------------------------------------");

    let energized_grid = transfer_light(input_task_1);

    println!("{}", show_energized(&energized_grid));
    println!("--------------------------------------");

    let num_energized: usize = energized_grid
        .iter()
        .map(|row| row.iter().filter(|cell| !cell.beams.is_empty()).count())
        .sum();

    println!("Answer Part 1: {:?}", num_energized);

    // construct a vector of all possible starting points
    let borders: Vec<_> = izip!(0..input.len(), iter::repeat(0), iter::repeat(Beam::Right))
        .chain(izip!(
            0..input.len(),
            iter::repeat(input[0].len() - 1),
            iter::repeat(Beam::Left)
        ))
        .chain(izip!(
            iter::repeat(0),
            0..input[0].len(),
            iter::repeat(Beam::Down)
        ))
        .chain(izip!(
            iter::repeat(input.len() - 1),
            0..input[0].len(),
            iter::repeat(Beam::Up)
        ))
        .into_iter()
        .collect();

    // find the starting point that energizes the most cells
    let max_from_top = borders
        .into_par_iter()
        .map(|(row_id, column_id, direction)| {
            let mut input_with_light = input.clone();
            input_with_light[row_id][column_id] = Space {
                input_beam: Some(direction),
                ..(input_with_light[row_id][column_id].clone())
            };

            transfer_light(input_with_light)
                .iter()
                .map(|row| row.iter().filter(|cell| !cell.beams.is_empty()).count())
                .sum::<usize>()
        })
        .max();

    println!("Answer Part 2: {:?}", max_from_top);

    Ok(())
}
