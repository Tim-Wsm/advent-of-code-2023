/*
--- Day 11: Cosmic Expansion ---

You continue following signs for "Hot Springs" and eventually come across an
observatory. The Elf within turns out to be a researcher studying cosmic
expansion using the giant telescope here.

He doesn't know anything about the missing machine parts; he's only visiting for
this research project. However, he confirms that the hot springs are the
next-closest area likely to have people; he'll even take you straight there once
he's done with today's observation analysis.

Maybe you can help him with the analysis to speed things up?

The researcher has collected a bunch of data and compiled the data into a single
giant image (your puzzle input). The image includes empty space (.) and galaxies
(#). For example:

...#......
.......#..
#.........
..........
......#...
.#........
.........#
..........
.......#..
#...#.....

path between every pair of galaxies. However, there's a catch: the universe
expanded in the time it took the light from those galaxies to reach the
observatory.

Due to something involving gravitational effects, only some space expands. In
fact, the result is that any rows or columns that contain no galaxies should all
actually be twice as big.

In the above example, three columns and two rows contain no galaxies:

   v  v  v
 ...#......
 .......#..
 #.........
>..........<
 ......#...
 .#........
 .........#
>..........<
 .......#..
 #...#.....
   ^  ^  ^

These rows and columns need to be twice as big; the result of cosmic expansion
therefore looks like this:

....#........
.........#...
#............
.............
.............
........#....
.#...........
............#
.............
.............
.........#...
#....#.......

Equipped with this expanded universe, the shortest path between every pair of
galaxies can be found. It can help to assign every galaxy a unique number:

....1........
.........2...
3............
.............
.............
........4....
.5...........
............6
.............
.............
.........7...
8....9.......

In these 9 galaxies, there are 36 pairs. Only count each pair once; order within
the pair doesn't matter. For each pair, find any shortest path between the two
galaxies using only steps that move up, down, left, or right exactly one . or #
at a time. (The shortest path between two galaxies is allowed to pass through
another galaxy.)

For example, here is one of the shortest paths between galaxies 5 and 9:

....1........
.........2...
3............
.............
.............
........4....
.5...........
.##.........6
..##.........
...##........
....##...7...
8....9.......

This path has length 9 because it takes a minimum of nine steps to get from
galaxy 5 to galaxy 9 (the eight locations marked # plus the step onto galaxy 9
itself). Here are some other example shortest path lengths:

- Between galaxy 1 and galaxy 7: 15
- Between galaxy 3 and galaxy 6: 17
- Between galaxy 8 and galaxy 9: 5

In this example, after expanding the universe, the sum of the shortest path
between all 36 pairs of galaxies is 374.

Expand the universe, then find the length of the shortest path between every
pair of galaxies. What is the sum of these lengths?

--- Part Two ---

The galaxies are much older (and thus much farther apart) than the researcher
initially estimated.

Now, instead of the expansion you did before, make each empty row or column one
million times larger. That is, each empty row should be replaced with 1000000
empty rows, and each empty column should be replaced with 1000000 empty columns.

(In the example above, if each empty row or column were merely 10 times larger,
the sum of the shortest paths between every pair of galaxies would be 1030. If
each empty row or column were merely 100 times larger, the sum of the shortest
paths between every pair of galaxies would be 8410. However, your universe will
need to expand far beyond these values.)

Starting with the same initial image, expand the universe according to these new
rules, then find the length of the shortest path between every pair of galaxies.
What is the sum of these lengths?
*/

use std::{env, error::Error, fs};

use std::collections::HashSet;

use nom::{
    branch::alt,
    character::complete::{char, newline},
    combinator::map,
    multi::{many1, separated_list1},
    IResult,
};

use rayon::prelude::*;

/*--------------------------- Parsing -----------------------------------------*/

#[derive(PartialEq, Clone, Copy)]
enum Space {
    Galaxy(usize),
    Empty(usize),
}

fn parse_input(input: &str) -> IResult<&str, Vec<Vec<Space>>> {
    let mut unique_id = 0;

    let universe_grid = separated_list1(
        newline,
        many1(alt((
            map(char('.'), |_| Space::Empty(1)),
            map(char('#'), |_| {
                unique_id = unique_id + 1;
                Space::Galaxy(unique_id)
            }),
        ))),
    )(input);

    universe_grid
}

/*--------------------------- Printing ----------------------------------------*/

fn print_universe_grid(universe_grid: &Vec<Vec<Space>>) {
    universe_grid.iter().for_each(|row| {
        row.iter().for_each(|cell| match *cell {
            Space::Empty(_) => print!("."),
            Space::Galaxy(_) => print!("*"),
        });
        print!("\n");
    });
}

/*--------------------------- Helper Functions --------------------------------*/

fn expand_universe(universe_grid: &Vec<Vec<Space>>, empty_size: usize) -> Vec<Vec<Space>> {
    // find empty rows
    let empty_rows: Vec<usize> = (0..universe_grid.len())
        .into_iter()
        .filter(|row_id| {
            universe_grid[*row_id].iter().all(|c| match *c {
                Space::Empty(_) => true,
                Space::Galaxy(_) => false,
            })
        })
        .collect();

    // find empty columns
    let empty_columns: Vec<usize> = (0..universe_grid[0].len())
        .into_iter()
        .filter(|column_id| {
            (0..universe_grid.len()).into_iter().all(|row_id| {
                match universe_grid[row_id][*column_id] {
                    Space::Empty(_) => true,
                    Space::Galaxy(_) => false,
                }
            })
        })
        .collect();

    // expand space of empty columns / rows
    universe_grid
        .iter()
        .enumerate()
        .map(|(row_id, row)| {
            row.iter()
                .enumerate()
                .map(|(column_id, cell)| {
                    let in_empty_space = empty_rows.iter().any(|id| *id == row_id)
                        || empty_columns.iter().any(|id| *id == column_id);
                    match cell {
                        Space::Empty(_) if in_empty_space => Space::Empty(empty_size),
                        _ => cell.clone(),
                    }
                })
                .collect()
        })
        .collect()
}

fn find_galaxy_pairs(universe_grid: &Vec<Vec<Space>>) -> HashSet<(usize, usize)> {
    // collect all galaxy ids
    let galaxy_ids: Vec<usize> = universe_grid
        .iter()
        .map(|row| {
            row.iter().filter_map(|cell| match cell {
                Space::Empty(_) => None,
                Space::Galaxy(id) => Some(*id),
            })
        })
        .flatten()
        .collect();

    // generate all unique pairs of galaxy pairs where the smaller id is the
    // left element of the tuple and the bigger id is right element of the tuple
    galaxy_ids
        .iter()
        .map(|id_lhs| {
            galaxy_ids
                .iter()
                .map(|id_rhs| {
                    if *id_lhs < *id_rhs {
                        (*id_lhs, *id_rhs)
                    } else {
                        (*id_rhs, *id_lhs)
                    }
                })
                .collect::<Vec<(usize, usize)>>()
        })
        .flatten()
        .collect()
}

fn uid_to_coordinate(uid: usize, universe_grid: &Vec<Vec<Space>>) -> Option<(usize, usize)> {
    universe_grid.iter().enumerate().find_map(|(row_id, row)| {
        row.iter().enumerate().find_map(|(column_id, cell)| {
            if *cell == Space::Galaxy(uid) {
                Some((row_id, column_id))
            } else {
                None
            }
        })
    })
}

fn calc_distance(
    universe_grid: &Vec<Vec<Space>>,
    start_uid: usize,
    target_uid: usize,
) -> Option<usize> {
    // get the coordinates of the start and target
    let (start_row, start_column) = uid_to_coordinate(start_uid, universe_grid).unwrap();
    let (target_row, target_column) = uid_to_coordinate(target_uid, universe_grid).unwrap();

    let mut queue = vec![((start_row as i32, start_column as i32), 0)];
    let mut visited = HashSet::from([(start_row as i32, start_column as i32)]);

    // find the length by applying a breath first search
    while 0 < queue.len() {
        // pop the head of the queue
        let ((current_row, current_column), path_length) = queue.remove(0);

        // return if we have found the target location
        if current_row as usize == target_row && current_column as usize == target_column {
            return Some(path_length);
        }

        // add the current row to the list of visited rows
        visited.insert((current_row, current_column));

        // add all the surrounding positions to tail of the queue
        queue.append(
            &mut [
                // since start and target are sorted, we don't have to look "up"
                // (current_row - 1, current_column),
                (current_row, current_column - 1),
                (current_row, current_column + 1),
                (current_row + 1, current_column),
            ]
            .into_iter()
            .filter(|(row, column)| {
                0 <= *row
                    && *row < universe_grid.len() as i32
                    && 0 <= *column
                    && *column < universe_grid[0].len() as i32
            })
            // The added distance depends on the cell type. If the cell is in
            // "empty space" the distance can be larger than 1.
            .map(
                |(row, column)| match universe_grid[row as usize][column as usize] {
                    Space::Empty(distance) => ((row, column), path_length + distance),
                    Space::Galaxy(_) => ((row, column), path_length + 1),
                },
            )
            .collect::<Vec<((i32, i32), usize)>>(),
        );

        // remove all positions from the queue that we have already visited
        queue = queue
            .into_iter()
            .filter(|((row, column), _)| !visited.contains(&(*row, *column)))
            .collect();
    }

    None
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day10 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, universe_grid) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    let galaxy_pairs = find_galaxy_pairs(&universe_grid);

    // some debug prints
    println!("\n------------------------------");
    print_universe_grid(&universe_grid);
    println!("\n------------------------------");
    dbg!(galaxy_pairs.len());
    println!("\n------------------------------");

    let expanded_universe_grid_small = expand_universe(&universe_grid, 2);
    let sum_distances_small: usize = galaxy_pairs
        .clone()
        .into_par_iter()
        .map(|(start_uid, target_uid)| {
            calc_distance(&expanded_universe_grid_small, start_uid, target_uid).unwrap()
        })
        .sum();

    println!("Answer Part 1: {:?}", sum_distances_small);

    let expanded_universe_grid_big = expand_universe(&universe_grid, 1000000);
    let sum_distances_big: usize = galaxy_pairs
        .into_par_iter()
        .map(|(start_uid, target_uid)| {
            calc_distance(&expanded_universe_grid_big, start_uid, target_uid).unwrap()
        })
        .sum();

    println!("Answer Part 2: {:?}", sum_distances_big);

    Ok(())
}
