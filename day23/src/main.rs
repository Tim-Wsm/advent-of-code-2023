/*
--- Day 23: A Long Walk ---

The Elves resume water filtering operations! Clean water starts flowing over the
edge of Island Island.

They offer to help you go over the edge of Island Island, too! Just hold on
tight to one end of this impossibly long rope and they'll lower you down a safe
distance from the massive waterfall you just created.

As you finally reach Snow Island, you see that the water isn't really reaching
the ground: it's being absorbed by the air itself. It looks like you'll finally
have a little downtime while the moisture builds up to snow-producing levels.
Snow Island is pretty scenic, even without any snow; why not take a walk?

There's a map of nearby hiking trails (your puzzle input) that indicates paths
(.), forest (#), and steep slopes (^, >, v, and <).

For example:

#.#####################
#.......#########...###
#######.#########.#.###
###.....#.>.>.###.#.###
###v#####.#v#.###.#.###
###.>...#.#.#.....#...#
###v###.#.#.#########.#
###...#.#.#.......#...#
#####.#.#.#######.#.###
#.....#.#.#.......#...#
#.#####.#.#.#########v#
#.#...#...#...###...>.#
#.#.#v#######v###.###v#
#...#.>.#...>.>.#.###.#
#####v#.#.###v#.#.###.#
#.....#...#...#.#.#...#
#.#########.###.#.#.###
#...###...#...#...#.###
###.###.#.###v#####v###
#...#...#.#.>.>.#.>.###
#.###.###.#.###.#.#v###
#.....###...###...#...#
#####################.#

You're currently on the single path tile in the top row; your goal is to reach
the single path tile in the bottom row. Because of all the mist from the
waterfall, the slopes are probably quite icy; if you step onto a slope tile,
your next step must be downhill (in the direction the arrow is pointing). To
make sure you have the most scenic hike possible, never step onto the same tile
twice. What is the longest hike you can take?

In the example above, the longest hike you can take is marked with O, and your
starting position is marked S:

#S#####################
#OOOOOOO#########...###
#######O#########.#.###
###OOOOO#OOO>.###.#.###
###O#####O#O#.###.#.###
###OOOOO#O#O#.....#...#
###v###O#O#O#########.#
###...#O#O#OOOOOOO#...#
#####.#O#O#######O#.###
#.....#O#O#OOOOOOO#...#
#.#####O#O#O#########v#
#.#...#OOO#OOO###OOOOO#
#.#.#v#######O###O###O#
#...#.>.#...>OOO#O###O#
#####v#.#.###v#O#O###O#
#.....#...#...#O#O#OOO#
#.#########.###O#O#O###
#...###...#...#OOO#O###
###.###.#.###v#####O###
#...#...#.#.>.>.#.>O###
#.###.###.#.###.#.#O###
#.....###...###...#OOO#
#####################O#

This hike contains 94 steps. (The other possible hikes you could have taken were
90, 86, 82, 82, and 74 steps long.)

Find the longest hike you can take through the hiking trails listed on your map.
How many steps long is the longest hike?

--- Part Two ---

As you reach the trailhead, you realize that the ground isn't as slippery as you
expected; you'll have no problem climbing up the steep slopes.

Now, treat all slopes as if they were normal paths (.). You still want to make
sure you have the most scenic hike possible, so continue to ensure that you
never step onto the same tile twice. What is the longest hike you can take?

In the example above, this increases the longest hike to 154 steps:

#S#####################
#OOOOOOO#########OOO###
#######O#########O#O###
###OOOOO#.>OOO###O#O###
###O#####.#O#O###O#O###
###O>...#.#O#OOOOO#OOO#
###O###.#.#O#########O#
###OOO#.#.#OOOOOOO#OOO#
#####O#.#.#######O#O###
#OOOOO#.#.#OOOOOOO#OOO#
#O#####.#.#O#########O#
#O#OOO#...#OOO###...>O#
#O#O#O#######O###.###O#
#OOO#O>.#...>O>.#.###O#
#####O#.#.###O#.#.###O#
#OOOOO#...#OOO#.#.#OOO#
#O#########O###.#.#O###
#OOO###OOO#OOO#...#O###
###O###O#O###O#####O###
#OOO#OOO#O#OOO>.#.>O###
#O###O###O#O###.#.#O###
#OOOOO###OOO###...#OOO#
#####################O#

Find the longest hike you can take through the surprisingly dry hiking trails
listed on your map. How many steps long is the longest hike?

*/

use std::{env, error::Error, fs};

use std::collections::{HashMap, HashSet};

use nom::{
    branch::alt,
    character::complete::{char, newline},
    combinator::map,
    multi::{many1, separated_list1},
    IResult,
};

use itertools::*;

/*--------------------------- Model -------------------------------------------*/

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Ground {
    Forest,
    Path,
    Slope(Direction),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    x: usize,
    y: usize,
}

impl Position {
    fn direction_to(&self, other: &Self) -> Direction {
        if self.x == other.x && self.y < other.y {
            Direction::Down
        } else if self.x == other.x && self.y > other.y {
            Direction::Up
        } else if self.y == other.y && self.x < other.x {
            Direction::Right
        } else if self.y == other.y && self.x > other.x {
            Direction::Left
        } else {
            panic!("direction_to: positions are diagonal")
        }
    }

    fn up(&self) -> Self {
        Self {
            x: self.x,
            y: self.y - 1,
        }
    }

    fn down(&self) -> Self {
        Self {
            x: self.x,
            y: self.y + 1,
        }
    }

    fn left(&self) -> Self {
        Self {
            x: self.x - 1,
            y: self.y,
        }
    }
    fn right(&self) -> Self {
        Self {
            x: self.x + 1,
            y: self.y,
        }
    }
}
/*--------------------------- Parsing -----------------------------------------*/

fn parse_input(input: &str) -> IResult<&str, Vec<Vec<Ground>>> {
    separated_list1(
        newline,
        many1(alt((
            map(char('.'), |_| Ground::Path),
            map(char('#'), |_| Ground::Forest),
            map(char('>'), |_| Ground::Slope(Direction::Right)),
            map(char('<'), |_| Ground::Slope(Direction::Left)),
            map(char('^'), |_| Ground::Slope(Direction::Up)),
            map(char('v'), |_| Ground::Slope(Direction::Down)),
        ))),
    )(input)
}

/*--------------------------- Helper Functions --------------------------------*/

fn find_longest_paths_graph(
    graph: &HashMap<Position, Vec<(Position, usize)>>,
    start: Position,
    target: Position,
) -> HashSet<Vec<(Position, usize)>> {
    let mut intermediate_paths: HashSet<Vec<(Position, usize)>> = HashSet::from([vec![(start, 1)]]);
    let mut paths: HashSet<Vec<(Position, usize)>> = HashSet::new();

    while 0 < intermediate_paths.len() {
        let (new_paths, new_intermediate_paths): (HashSet<_>, HashSet<_>) = intermediate_paths
            .into_iter()
            .map(|path| {
                // extend every path with the neighbours of the last node
                let (last_position, _) = path.last().unwrap();
                graph[last_position]
                    .iter()
                    // nodes are only allowed to be visited once
                    .filter(|(position, _)| {
                        path.iter()
                            .all(|(other_position, _)| position != other_position)
                    })
                    .map(|(position, distance)| {
                        let mut new_path = Vec::with_capacity(path.len() + 1);
                        new_path.extend(path.clone());
                        new_path.push((*position, *distance));
                        new_path
                    })
                    .collect::<Vec<_>>()
            })
            .filter(|paths| 0 < paths.len()) // if no further steps can be taken, this is a dead end
            .flatten()
            .partition(|path| {
                if let Some((last, _dist)) = path.last() {
                    *last == target
                } else {
                    false
                }
            });

        intermediate_paths = new_intermediate_paths;
        paths.extend(new_paths);
    }

    paths
}

fn follow_until_crossing<F>(
    grid: &Vec<Vec<Ground>>,
    start: Position,
    direction: Direction,
    next_positions_f: F,
) -> Option<(Position, usize)>
where
    F: Fn(Ground, Position) -> Vec<(isize, isize)> + Copy,
{
    let mut visited = HashSet::from([start]);

    let mut next_opt = match direction {
        Direction::Up if grid[start.x][start.y - 1] != Ground::Slope(Direction::Down) => {
            Some(start.up())
        }
        Direction::Down if grid[start.x][start.y + 1] != Ground::Slope(Direction::Up) => {
            Some(start.down())
        }
        Direction::Left if grid[start.x - 1][start.y] != Ground::Slope(Direction::Right) => {
            Some(start.left())
        }
        Direction::Right if grid[start.x + 1][start.y] != Ground::Slope(Direction::Left) => {
            Some(start.right())
        }
        _ => None,
    };

    while let Some(next) = next_opt {
        visited.insert(next);

        let next_positions = next_positions_f(grid[next.y][next.x], next);

        // if we are at the edge, return it as a node
        if next_positions.iter().any(|(x, y)| {
            *x < 0 || grid[0].len() <= (*x as usize) || *y < 0 || grid.len() <= (*y as usize)
        }) {
            return Some((next, visited.len() - 1));
        }

        // otherwise follow the edge
        let neighbours: Vec<_> = next_positions
            .into_iter()
            .map(|(x, y)| (x as usize, y as usize))
            .map(|(x, y)| Position { x, y })
            .filter(|position| grid[position.y][position.x] != Ground::Forest)
            .filter(|position| !visited.contains(position))
            .collect();

        match neighbours.len() {
            0 => next_opt = None,
            1 => next_opt = Some(neighbours[0]),
            _ => return Some((next, visited.len() - 1)),
        }
    }

    None
}

fn grid_to_graph<F>(
    grid: &Vec<Vec<Ground>>,
    next_positions_f: F,
) -> HashMap<Position, Vec<(Position, usize)>>
where
    F: Fn(Ground, Position) -> Vec<(isize, isize)> + Copy,
{
    // add start and the following node
    let start = Position { x: 1, y: 0 };
    let start_neighbour: Vec<_> =
        follow_until_crossing(grid, start, Direction::Down, next_positions_f)
            .into_iter()
            .collect();

    // add end and the following node
    let end = Position {
        x: grid[0].len() - 2,
        y: grid.len() - 1,
    };
    let end_neighbour: Vec<_> = follow_until_crossing(grid, end, Direction::Up, next_positions_f)
        .into_iter()
        .collect();

    // Visit every node, if it has more than 2 edges it is a new node. Then
    // calculate the neighbours and their distances.
    (1..grid[0].len())
        .cartesian_product(1..grid.len())
        .map(|(x, y)| Position { x, y })
        .filter(|position| grid[position.y][position.x] != Ground::Forest)
        .filter_map(|position| {
            let potential_neighbours: Vec<_> =
                next_positions_f(grid[position.y][position.x], position)
                    .into_iter()
                    .filter(|(x, _y)| 0 <= *x && (*x as usize) < grid[0].len())
                    .filter(|(_x, y)| 0 <= *y && (*y as usize) < grid.len())
                    .map(|(x, y)| (x as usize, y as usize))
                    .filter(|(x, y)| grid[*y][*x] != Ground::Forest)
                    .map(|(x, y)| Position { x, y })
                    .collect();

            if potential_neighbours.len() < 3 {
                return None;
            }

            let neighbours = potential_neighbours
                .into_iter()
                .filter_map(|neighbour| {
                    follow_until_crossing(
                        grid,
                        position,
                        position.direction_to(&neighbour),
                        next_positions_f,
                    )
                })
                .collect();

            Some((position, neighbours))
        })
        .chain([(start, start_neighbour)].into_iter())
        .chain([(end, end_neighbour)].into_iter())
        .collect()
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day23 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, grid) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    let start = Position { x: 1, y: 0 };
    let target = Position {
        x: grid[0].len() - 2,
        y: grid.len() - 1,
    };

    let next_positions_slopes = |tile: Ground, pos: Position| match tile {
        Ground::Slope(Direction::Up) => vec![(pos.x as isize, pos.y as isize - 1)],
        Ground::Slope(Direction::Down) => vec![(pos.x as isize, pos.y as isize + 1)],
        Ground::Slope(Direction::Left) => vec![(pos.x as isize - 1, pos.y as isize)],
        Ground::Slope(Direction::Right) => vec![(pos.x as isize + 1, pos.y as isize)],
        Ground::Path => vec![
            (pos.x as isize + 1, pos.y as isize),
            (pos.x as isize - 1, pos.y as isize),
            (pos.x as isize, pos.y as isize + 1),
            (pos.x as isize, pos.y as isize - 1),
        ],
        Ground::Forest => unreachable!(),
    };

    let graph_slopes = grid_to_graph(&grid, next_positions_slopes);

    assert!(graph_slopes.iter().all(|(_, neighbours)| neighbours
        .iter()
        .all(|(neighbour, _distance)| graph_slopes.contains_key(neighbour))));

    let paths_slopes_graph: Vec<_> = find_longest_paths_graph(&graph_slopes, start, target)
        .into_iter()
        .sorted_by_key(|path| path.iter().map(|(_, dist)| dist).sum::<usize>())
        .collect();

    let longest_path = paths_slopes_graph.last().unwrap();

    println!(
        "Answer Part 1: {:?}",
        longest_path.iter().map(|(_, dist)| dist).sum::<usize>() - 1
    );

    let next_positions_all = |_tile: Ground, pos: Position| {
        vec![
            (pos.x as isize + 1, pos.y as isize),
            (pos.x as isize - 1, pos.y as isize),
            (pos.x as isize, pos.y as isize + 1),
            (pos.x as isize, pos.y as isize - 1),
        ]
    };

    let graph_all = grid_to_graph(&grid, next_positions_all);

    let paths_all_graph: Vec<_> = find_longest_paths_graph(&graph_all, start, target)
        .into_iter()
        .sorted_by_key(|path| path.iter().map(|(_, dist)| dist).sum::<usize>())
        .collect();

    let longest_path = paths_all_graph.last().unwrap();

    println!(
        "Answer Part 2: {:?}",
        longest_path.iter().map(|(_, dist)| dist).sum::<usize>() - 1
    );

    Ok(())
}
