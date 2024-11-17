/*
--- Day 21: Step Counter ---

You manage to catch the airship right as it's dropping someone else off on their
all-expenses-paid trip to Desert Island! It even helpfully drops you off near
the gardener and his massive farm.

"You got the sand flowing again! Great work! Now we just need to wait until we
have enough sand to filter the water for Snow Island and we'll have snow again
in no time."

While you wait, one of the Elves that works with the gardener heard how good you
are at solving problems and would like your help. He needs to get his steps in
for the day, and so he'd like to know which garden plots he can reach with
exactly his remaining 64 steps.

He gives you an up-to-date map (your puzzle input) of his starting position (S),
garden plots (.), and rocks (#). For example:

...........
.....###.#.
.###.##..#.
..#.#...#..
....#.#....
.##..S####.
.##..#...#.
.......##..
.##.#.####.
.##..##.##.
...........

The Elf starts at the starting position (S) which also counts as a garden plot.
Then, he can take one step north, south, east, or west, but only onto tiles that
are garden plots. This would allow him to reach any of the tiles marked O:

...........
.....###.#.
.###.##..#.
..#.#...#..
....#O#....
.##.OS####.
.##..#...#.
.......##..
.##.#.####.
.##..##.##.
...........

Then, he takes a second step. Since at this point he could be at either tile
marked O, his second step would allow him to reach any garden plot that is one
step north, south, east, or west of any tile that he could have reached after
the first step:

...........
.....###.#.
.###.##..#.
..#.#O..#..
....#.#....
.##O.O####.
.##.O#...#.
.......##..
.##.#.####.
.##..##.##.
...........

After two steps, he could be at any of the tiles marked O above, including the
starting position (either by going north-then-south or by going west-then-east).

A single third step leads to even more possibilities:

...........
.....###.#.
.###.##..#.
..#.#.O.#..
...O#O#....
.##.OS####.
.##O.#...#.
....O..##..
.##.#.####.
.##..##.##.
...........

He will continue like this until his steps for the day have been exhausted.
After a total of 6 steps, he could reach any of the garden plots marked O:

...........
.....###.#.
.###.##.O#.
.O#O#O.O#..
O.O.#.#.O..
.##O.O####.
.##.O#O..#.
.O.O.O.##..
.##.#.####.
.##O.##.##.
...........

In this example, if the Elf's goal was to get exactly 6 more steps today, he
could use them to reach any of 16 garden plots.

However, the Elf actually needs to get 64 steps today, and the map he's handed
you is much larger than the example map.

Starting from the garden plot marked S on your map, how many garden plots could
the Elf reach in exactly 64 steps?

*/

use std::{env, error::Error, fmt, fs};

use std::collections::HashSet;

use nom::{
    branch::alt,
    character::complete::{char, newline},
    combinator::map,
    multi::{many1, separated_list1},
    IResult,
};

use itertools::*;

// TODO: cleanup
// use rayon::prelude::*;

/*--------------------------- Model -------------------------------------------*/

#[derive(PartialEq)]
enum Ground {
    Start,
    Garden,
    Rock,
}

impl fmt::Debug for Ground {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ground::Start => write!(f, "S"),
            Ground::Garden => write!(f, "."),
            Ground::Rock => write!(f, "#"),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Coordinate {
    x: usize,
    y: usize,
}

impl Coordinate {
    fn move_down(&self, _lim_x: usize, lim_y: usize) -> Option<Self> {
        let y = self.y + 1;
        if y < lim_y {
            Some(Coordinate { x: self.x, y })
        } else {
            None
        }
    }

    fn move_right(&self, lim_x: usize, _lim_y: usize) -> Option<Self> {
        let x = self.x + 1;
        if x < lim_x {
            Some(Coordinate { x, y: self.y })
        } else {
            None
        }
    }

    fn move_up(&self, _lim_x: usize, _lim_y: usize) -> Option<Self> {
        if 0 <= self.y as isize - 1 {
            let y = self.y - 1;
            Some(Coordinate { x: self.x, y })
        } else {
            None
        }
    }

    fn move_left(&self, _lim_x: usize, _lim_y: usize) -> Option<Self> {
        if 0 <= self.x as isize - 1 {
            let x = self.x - 1;
            Some(Coordinate { x, y: self.y })
        } else {
            None
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct CoordinateInfinite {
    x: isize,
    y: isize,
}

impl CoordinateInfinite {
    fn move_down(&self) -> Self {
        Self {
            x: self.x,
            y: self.y + 1,
        }
    }

    fn move_right(&self) -> Self {
        Self {
            x: self.x + 1,
            y: self.y,
        }
    }

    fn move_up(&self) -> Self {
        Self {
            x: self.x,
            y: self.y - 1,
        }
    }

    fn move_left(&self) -> Self {
        Self {
            x: self.x - 1,
            y: self.y,
        }
    }

    fn to_finite(&self, lim_x: usize, lim_y: usize) -> Coordinate {
        Coordinate {
            x: if 0 <= self.x {
                self.x as usize % lim_x
            } else {
                (lim_x - (isize::abs(self.x) as usize % lim_x)) % lim_x
            },
            y: if 0 <= self.y {
                self.y as usize % lim_y
            } else {
                (lim_y - (isize::abs(self.y) as usize % lim_y)) % lim_y
            },
        }
    }

    fn manhatten_distance(&self, other: &Self) -> isize {
        isize::abs(self.x - other.x) + isize::abs(self.y - other.y)
    }
}

/*--------------------------- Parsing -----------------------------------------*/

fn parse_input(input: &str) -> IResult<&str, Vec<Vec<Ground>>> {
    separated_list1(
        newline,
        many1(alt((
            map(char('S'), |_| Ground::Start),
            map(char('.'), |_| Ground::Garden),
            map(char('#'), |_| Ground::Rock),
        ))),
    )(input)
}

/*--------------------------- Printing ----------------------------------------*/

fn _print_grid(grid: &Vec<Vec<Ground>>, start: CoordinateInfinite, steps: isize) {
    ((start.x - steps)..=(start.x + steps)).for_each(|x| {
        ((start.y - steps)..=(start.y + steps)).for_each(|y| {
            let position = CoordinateInfinite { x, y };
            let finite_position = position.to_finite(grid[0].len(), grid.len());
            print!("{:?}", grid[finite_position.y][finite_position.x])
        });
        println!();
    })
}

/*--------------------------- Helper Functions --------------------------------*/

fn positions_from(
    grid: &Vec<Vec<Ground>>,
    mut positions: HashSet<Coordinate>,
    steps: usize,
) -> HashSet<Coordinate> {
    for _ in 0..steps {
        positions = positions
            .into_iter()
            .map(|position| {
                [
                    position.move_up(grid[0].len(), grid.len()),
                    position.move_down(grid[0].len(), grid.len()),
                    position.move_left(grid[0].len(), grid.len()),
                    position.move_right(grid[0].len(), grid.len()),
                ]
                .into_iter()
                .filter_map(|x| x)
                .filter(|next_position| {
                    grid[next_position.y][next_position.x] == Ground::Start
                        || grid[next_position.y][next_position.x] == Ground::Garden
                })
            })
            .flatten()
            .collect();
    }

    positions
}

fn num_positions_from_infinite(
    grid: &Vec<Vec<Ground>>,
    mut positions: HashSet<CoordinateInfinite>,
    steps: usize,
) -> usize {
    let mut visited: HashSet<CoordinateInfinite> = positions.clone();
    let mut prev_visited: HashSet<CoordinateInfinite>;

    let mut num_reachable: usize = 0;

    for i in 0..steps {
        prev_visited = visited;
        visited = positions.clone();

        if (steps % 2 == 0 && i % 2 == 0) || (steps % 2 == 1 && i % 2 == 1) {
            num_reachable += positions.len();
        }

        positions = positions
            .into_iter()
            .map(|position| {
                [
                    position.move_up(),
                    position.move_down(),
                    position.move_left(),
                    position.move_right(),
                ]
                .into_iter()
                .filter(|next_position| {
                    let finite_position = next_position.to_finite(grid[0].len(), grid.len());
                    grid[finite_position.y][finite_position.x] == Ground::Start
                        || grid[finite_position.y][finite_position.x] == Ground::Garden
                })
                .filter(|next_position| {
                    !visited.contains(next_position) && !prev_visited.contains(next_position)
                })
            })
            .flatten()
            .collect();
    }

    num_reachable + positions.len()
}

fn num_inner_diamonds(width: usize) -> usize {
    let mut count = width;

    for i in 1..f64::ceil(width as f64 / 2.0) as usize {
        count += (width - (i * 2)) * 2;
    }

    count
}

fn num_inner_diamonds_odd(width: usize) -> usize {
    let mut count = 1;

    for i in 1..=f64::ceil(width as f64 / 2.0) as usize {
        if i % 2 == 1 {
            count += (i - 1) * 4;
        }
    }

    count
}

fn reachable(grid: &Vec<Vec<Ground>>, start: Coordinate) -> HashSet<Coordinate> {
    let mut visited: HashSet<Coordinate> = HashSet::new();

    let mut next: Vec<Coordinate> = vec![start];

    while let Some(position) = next.pop() {
        visited.insert(position);

        let next_positions = [
            position.move_up(grid[0].len(), grid.len()),
            position.move_down(grid[0].len(), grid.len()),
            position.move_left(grid[0].len(), grid.len()),
            position.move_right(grid[0].len(), grid.len()),
        ]
        .into_iter()
        .filter_map(|x| x)
        .filter(|next_position| grid[next_position.y][next_position.x] != Ground::Rock)
        .filter(|next_position| !visited.contains(next_position));

        next.extend(next_positions);
    }

    visited
}

// This function "abuses" the diamond shape of the input. In this case only the
// number of "non"-rock cells in the theoretically reachable area has to be
// counted and no pathfinding has to be done.
fn approx_num_positions(grid: &Vec<Vec<Ground>>, start: CoordinateInfinite, steps: isize) -> usize {
    let reachable_positions = reachable(&grid, start.to_finite(grid[0].len(), grid.len()));

    let count_viable_positions = |cords: Vec<(isize, isize)>| {
        cords
            .into_iter()
            .map(|(x, y)| CoordinateInfinite { x, y })
            .filter(|position| {
                let finite_position = position.to_finite(grid[0].len(), grid.len());
                grid[finite_position.y][finite_position.x] != Ground::Rock
                    && reachable_positions.contains(&finite_position)
            })
            .filter(|position| {
                let distance = start.manhatten_distance(position);
                (steps % 2 == 0 && distance % 2 == 0) || (steps % 2 == 1 && distance % 2 == 1)
            })
            .count()
    };

    let distance_to = |(x1, y1), (x2, y2)| isize::abs(x1 - x2) + isize::abs(y1 - y2);

    assert!(grid[0].len() == grid.len());
    let grid_len = grid.len() as isize;

    let cords_inner_odd: Vec<_> = (0..grid_len)
        .cartesian_product(0..grid_len)
        .filter(|(x, y)| distance_to((start.x, start.y), (*x, *y)) <= start.x)
        .collect();

    let cords_inner_even: Vec<_> = (grid_len..grid_len * 2)
        .cartesian_product(0..grid_len)
        .filter(|(x, y)| distance_to((start.x, start.y), (*x - grid_len, *y)) <= start.x)
        .collect();

    let cords_outer_odd: Vec<_> = (0..grid_len)
        .cartesian_product(0..grid_len)
        .filter(|(x, y)| start.x < distance_to((start.x, start.y), (*x, *y)))
        .collect();

    let cords_outer_even: Vec<_> = (0..grid_len)
        .cartesian_product(grid_len..grid_len * 2)
        .filter(|(x, y)| start.x < distance_to((start.x, start.y), (*x, *y - grid_len)))
        .collect();

    let width_in_grids = ((steps * 2 + 1) / grid_len) as usize;

    let num_inner_odd = num_inner_diamonds_odd(width_in_grids);
    let num_inner_even = num_inner_diamonds(width_in_grids) - num_inner_odd;

    let num_outer_diamonds = num_inner_diamonds(width_in_grids) - 1;

    num_inner_odd * count_viable_positions(cords_inner_odd)
        + num_inner_even * count_viable_positions(cords_inner_even)
        + num_outer_diamonds / 2 * count_viable_positions(cords_outer_odd)
        + num_outer_diamonds / 2 * count_viable_positions(cords_outer_even)
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day21 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, grid) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    let start_finite = Coordinate {
        y: grid
            .iter()
            .position(|row| row.iter().any(|x| *x == Ground::Start))
            .unwrap(),
        x: grid
            .iter()
            .filter_map(|row| row.iter().position(|cell| *cell == Ground::Start))
            .collect::<Vec<_>>()[0],
    };

    let steps = 64;
    let positions = positions_from(&grid, HashSet::from([start_finite]), steps);

    println!("Answer Part 1: {:?}", positions.len());

    let start = CoordinateInfinite {
        y: grid
            .iter()
            .position(|row| row.iter().any(|x| *x == Ground::Start))
            .unwrap() as isize,
        x: grid
            .iter()
            .filter_map(|row| row.iter().position(|cell| *cell == Ground::Start))
            .collect::<Vec<_>>()[0] as isize,
    };

    // number of steps from the task description
    let steps: isize = 26501365;

    // assert that the grid is square and the start is in the middle
    assert!(grid[0].len() == grid.len());
    assert!(grid[0].len() / 2 == start.x as usize);
    assert!(grid.len() / 2 == start.y as usize);

    // assert that given number of steps can be reached exactly by repeating the
    // grid "reps" number of times
    let init_steps = start.x;
    let grid_size = grid[0].len() as isize;
    assert!(((steps - init_steps) / grid_size) * grid_size + init_steps == steps);

    let test_approx = |steps_test| {
        let approx_num_positions_small = approx_num_positions(&grid, start, steps_test);
        let num_positions_small =
            num_positions_from_infinite(&grid, HashSet::from([start]), steps_test as usize);
        assert!(approx_num_positions_small == num_positions_small);
    };

    // assert that the approximation works for a smaller number of reps
    test_approx(init_steps);
    test_approx(init_steps + grid_size);
    test_approx(init_steps + grid_size * 2);
    test_approx(init_steps + grid_size * 3);
    test_approx(init_steps + grid_size * 4);
    test_approx(init_steps + grid_size * 10);

    let approx = approx_num_positions(&grid, start, steps);

    println!("Answer Part 1: {:?}", approx);

    Ok(())
}
