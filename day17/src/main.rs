/*
--- Day 17: Clumsy Crucible ---

The lava starts flowing rapidly once the Lava Production Facility is
operational. As you leave, the reindeer offers you a parachute, allowing you to
quickly reach Gear Island.

As you descend, your bird's-eye view of Gear Island reveals why you had trouble
finding anyone on your way up: half of Gear Island is empty, but the half below
you is a giant factory city!

You land near the gradually-filling pool of lava at the base of your new
lavafall. Lavaducts will eventually carry the lava throughout the city, but to
make use of it immediately, Elves are loading it into large crucibles on wheels.

The crucibles are top-heavy and pushed by hand. Unfortunately, the crucibles
become very difficult to steer at high speeds, and so it can be hard to go in a
straight line for very long.

To get Desert Island the machine parts it needs as soon as possible, you'll need
to find the best way to get the crucible from the lava pool to the machine parts
factory. To do this, you need to minimize heat loss while choosing a route that
doesn't require the crucible to go in a straight line for too long.

Fortunately, the Elves here have a map (your puzzle input) that uses traffic
patterns, ambient temperature, and hundreds of other parameters to calculate
exactly how much heat loss can be expected for a crucible entering any
particular city block.

For example:

2413432311323
3215453535623
3255245654254
3446585845452
4546657867536
1438598798454
4457876987766
3637877979653
4654967986887
4564679986453
1224686865563
2546548887735
4322674655533

Each city block is marked by a single digit that represents the amount of heat
loss if the crucible enters that block. The starting point, the lava pool, is
the top-left city block; the destination, the machine parts factory, is the
bottom-right city block. (Because you already start in the top-left block, you
don't incur that block's heat loss unless you leave that block and then return
to it.)

Because it is difficult to keep the top-heavy crucible going in a straight line
for very long, it can move at most three blocks in a single direction before it
must turn 90 degrees left or right. The crucible also can't reverse direction;
after entering each city block, it may only turn left, continue straight, or
turn right.

One way to minimize heat loss is this path:

2>>34^>>>1323
32v>>>35v5623
32552456v>>54
3446585845v52
4546657867v>6
14385987984v4
44578769877v6
36378779796v>
465496798688v
456467998645v
12246868655<v
25465488877v5
43226746555v>

This path never moves more than three consecutive blocks in the same direction
and incurs a heat loss of only 102.

Directing the crucible from the lava pool to the machine parts factory, but not
moving more than three consecutive blocks in the same direction, what is the
least heat loss it can incur?

--- Part Two ---

The crucibles of lava simply aren't large enough to provide an adequate supply
of lava to the machine parts factory. Instead, the Elves are going to upgrade to
ultra crucibles.

Ultra crucibles are even more difficult to steer than normal crucibles. Not only
do they have trouble going in a straight line, but they also have trouble
turning!

Once an ultra crucible starts moving in a direction, it needs to move a minimum
of four blocks in that direction before it can turn (or even before it can stop
at the end). However, it will eventually start to get wobbly: an ultra crucible
can move a maximum of ten consecutive blocks without turning.

In the above example, an ultra crucible could follow this path to minimize heat
loss:

2>>>>>>>>1323
32154535v5623
32552456v4254
34465858v5452
45466578v>>>>
143859879845v
445787698776v
363787797965v
465496798688v
456467998645v
122468686556v
254654888773v
432267465553v

In the above example, an ultra crucible would incur the minimum possible heat
loss of 94.

Here's another example:

111111111111
999999999991
999999999991
999999999991
999999999991

Sadly, an ultra crucible would need to take an unfortunate path like this one:

1>>>>>>>1111
9999999v9991
9999999v9991
9999999v9991
9999999v>>>>

This route causes the ultra crucible to incur the minimum possible heat loss of
71.

Directing the ultra crucible from the lava pool to the machine parts factory,
what is the least heat loss it can incur?
*/

use std::{env, error::Error, fs};

use std::collections::HashMap;

use nom::{
    character::complete::{digit1, newline},
    combinator::map,
    multi::separated_list1,
    IResult,
};

use itertools::*;

/*--------------------------- Parsing -----------------------------------------*/

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Coordinate {
    x: usize,
    y: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Path {
    heat_loss: usize,
    steps: Vec<Coordinate>,
}

fn parse_input(input: &str) -> IResult<&str, Vec<Vec<usize>>> {
    separated_list1(
        newline,
        map(digit1, |d: &str| {
            d.chars()
                .map(|c| c.to_digit(10).unwrap() as usize)
                .collect()
        }),
    )(input)
}

/*--------------------------- Printing ----------------------------------------*/

fn _print_path(grid: &Vec<Vec<usize>>, path: &Path) {
    (0..grid.len()).for_each(|row_id| {
        (0..grid[0].len()).for_each(|column_id| {
            if path
                .steps
                .iter()
                .any(|pos| pos.x == row_id && pos.y == column_id)
            {
                print!("x")
            } else {
                print!("{}", grid[row_id][column_id])
            }
        });
        println!("");
    });
}

/*--------------------------- Helper Functions --------------------------------*/

fn last_direction_changes(steps: &Vec<Coordinate>) -> (usize, usize) {
    if steps.len() == 0 {
        return (1, 1);
    }

    let last_pos = steps.last().unwrap();

    let x_chain_len = steps
        .iter()
        .rev()
        .take_while(|step| step.y == last_pos.y)
        .count();

    let y_chain_len = steps
        .iter()
        .rev()
        .take_while(|step| step.x == last_pos.x)
        .count();

    (x_chain_len, y_chain_len)
}

fn find_shortest_path<F, G>(
    start: Coordinate,
    target: Coordinate,
    grid: &Vec<Vec<usize>>,
    path_filter: F,
    final_filter: G,
) -> Option<Path>
where
    F: Fn(&Path) -> bool,
    G: Fn(&Path) -> bool,
{
    let mut queue = vec![Path {
        heat_loss: 0,
        steps: vec![start],
    }];

    let mut best_losses: HashMap<
        (
            Coordinate,
            Option<Coordinate>,
            (usize, usize),
            // (usize, usize),
        ),
        Path,
    > = HashMap::new();

    while !queue.is_empty() {
        // take path with lowest heat loss from the queue
        let path = queue.pop().unwrap();

        // if we have already visited a node from the same direction with the
        // same chain lengths of x and y moves, check if the already considered
        // path is better
        // -> if yes continue
        // -> if no update map and consider new path
        let position = path.steps.last().unwrap();
        let prev_position_opt = path.steps.get(path.steps.len() - 2).cloned();
        let chain_lengths = last_direction_changes(&path.steps);
        // let chain_lengths_before_turn =
        //     last_direction_changes(&path.steps[0..path.steps.len() - 1].to_vec());

        if let Some(prev_best_loss_path) = best_losses.get(&(
            *position,
            prev_position_opt,
            chain_lengths,
            //chain_lengths_before_turn,
        )) {
            if prev_best_loss_path.heat_loss <= path.heat_loss {
                continue;
            }
        }
        best_losses.insert(
            (
                *position,
                prev_position_opt,
                chain_lengths,
                //   chain_lengths_before_turn,
            ),
            path.clone(),
        );

        // add all viable new paths extensions to the queue queue
        let new_paths = [
            (position.x as isize + 1, position.y as isize),
            (position.x as isize - 1, position.y as isize),
            (position.x as isize, position.y as isize - 1),
            (position.x as isize, position.y as isize + 1),
        ]
        .into_iter()
        // a coordinate is only viable if it is in bound of the grid
        .filter(|(x, y)| {
            0 <= *x && 0 <= *y && *x < grid.len() as isize && *y < grid[0].len() as isize
        })
        .map(|(x, y)| Coordinate {
            x: x as usize,
            y: y as usize,
        })
        // backwards steps are not allowed
        .filter(|new_position| path.steps.get(path.steps.len() - 2) != Some(new_position))
        .map(|next_position| Path {
            steps: path
                .steps
                .clone()
                .into_iter()
                .chain(vec![next_position].into_iter())
                .collect(),
            heat_loss: path.heat_loss + grid[next_position.x][next_position.y],
        })
        // filter according to the given condition
        .filter(&path_filter);

        queue.extend(new_paths);

        // sort the queue such that the currently "best" path will be handled next
        queue.sort_by_key(|path| -(path.heat_loss as isize));
    }

    let solutions: Vec<_> = best_losses
        .into_iter()
        .filter(|((position, _, _), _)| *position == target)
        .map(|((_, _, _), path)| path)
        .filter(&final_filter)
        .sorted_by_key(|path| path.heat_loss)
        .collect();

    solutions.get(0).cloned()
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day17 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, grid) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    let start = Coordinate { x: 0, y: 0 };
    let end = Coordinate {
        x: grid.len() - 1,
        y: grid[0].len() - 1,
    };

    let shortest_path = find_shortest_path(
        start,
        end,
        &grid,
        |path| {
            // a path is only viable if at most three steps are taken in one direction
            let (x_chain_len, y_chain_len) = last_direction_changes(&path.steps);
            x_chain_len < 5 && y_chain_len < 5
        },
        |_| true,
    );

    // print_path(&grid, &(shortest_path.clone().unwrap()));

    println!(
        "Answer Part 1: {:?}",
        shortest_path.map(|path| path.heat_loss)
    );

    let shortest_path = find_shortest_path(
        start,
        end,
        &grid,
        |path| {
            // a path is only viable if it has at least four steps and at most 10

            // every path shorter than 4 is initially valid and will be filtered later
            if path.steps.len() < 5 {
                return true;
            }

            // a path is removed if
            // - the path has a chain in one direction longer than 10
            let (x_chain_len, y_chain_len) = last_direction_changes(&path.steps);
            if !(x_chain_len < 12 && y_chain_len < 12) {
                return false;
            }

            // - the path has done a turn before doing 4 steps into one direction
            let (x_chain_len_before_turn, y_chain_len_before_turn) =
                last_direction_changes(&path.steps[0..path.steps.len() - 1].to_vec());

            !((x_chain_len == 1 && y_chain_len == 2 && x_chain_len_before_turn < 5)
                || (x_chain_len == 2 && y_chain_len == 1 && y_chain_len_before_turn < 5))
        },
        |path| {
            // it needs to move a minimum of four blocks in that direction
            // before it can turn (or even before it can stop at the end)
            let (x_chain_len, y_chain_len) = last_direction_changes(&path.steps);
            4 < x_chain_len || 4 < y_chain_len
        },
    );

    // print_path(&grid, &(shortest_path.clone().unwrap()));

    println!(
        "Answer Part 2: {:?}",
        shortest_path.map(|path| path.heat_loss)
    );

    Ok(())
}
