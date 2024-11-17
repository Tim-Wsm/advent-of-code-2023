/*
--- Day 8: Haunted Wasteland ---

You're still riding a camel across Desert Island when you spot a sandstorm
quickly approaching. When you turn to warn the Elf, she disappears before your
eyes! To be fair, she had just finished warning you about ghosts a few minutes
ago.

One of the camel's pouches is labeled "maps" - sure enough, it's full of
documents (your puzzle input) about how to navigate the desert. At least, you're
pretty sure that's what they are; one of the documents contains a list of
left/right instructions, and the rest of the documents seem to describe some
kind of network of labeled nodes.

It seems like you're meant to use the left/right instructions to navigate the
network. Perhaps if you have the camel follow the same instructions, you can
escape the haunted wasteland!

After examining the maps for a bit, two nodes stick out: AAA and ZZZ. You feel
like AAA is where you are now, and you have to follow the left/right
instructions until you reach ZZZ.

This format defines each node of the network individually. For example:

RL

AAA = (BBB, CCC)
BBB = (DDD, EEE)
CCC = (ZZZ, GGG)
DDD = (DDD, DDD)
EEE = (EEE, EEE)
GGG = (GGG, GGG)
ZZZ = (ZZZ, ZZZ)

Starting with AAA, you need to look up the next element based on the next
left/right instruction in your input. In this example, start with AAA and go
right (R) by choosing the right element of AAA, CCC. Then, L means to choose the
left element of CCC, ZZZ. By following the left/right instructions, you reach
ZZZ in 2 steps.

Of course, you might not find ZZZ right away. If you run out of left/right
instructions, repeat the whole sequence of instructions as necessary: RL really
means RLRLRLRLRLRLRLRL... and so on. For example, here is a situation that takes
6 steps to reach ZZZ:

LLR

AAA = (BBB, BBB)
BBB = (AAA, ZZZ)
ZZZ = (ZZZ, ZZZ)

Starting at AAA, follow the left/right instructions. How many steps are required
to reach ZZZ?

--- Part Two ---

The sandstorm is upon you and you aren't any closer to escaping the wasteland. You had the camel follow the instructions, but you've barely left your starting position. It's going to take significantly more steps to escape!

What if the map isn't for people - what if the map is for ghosts? Are ghosts even bound by the laws of spacetime? Only one way to find out.

After examining the maps a bit longer, your attention is drawn to a curious fact: the number of nodes with names ending in A is equal to the number ending in Z! If you were a ghost, you'd probably just start at every node that ends with A and follow all of the paths at the same time until they all simultaneously end up at nodes that end with Z.

For example:

LR

11A = (11B, XXX)
11B = (XXX, 11Z)
11Z = (11B, XXX)
22A = (22B, XXX)
22B = (22C, 22C)
22C = (22Z, 22Z)
22Z = (22B, 22B)
XXX = (XXX, XXX)

Here, there are two starting nodes, 11A and 22A (because they both end with A). As you follow each left/right instruction, use that instruction to simultaneously navigate away from both nodes you're currently on. Repeat this process until all of the nodes you're currently on end with Z. (If only some of the nodes you're on end with Z, they act like any other node and you continue as normal.) In this example, you would proceed as follows:

    Step 0: You are at 11A and 22A.
    Step 1: You choose all of the left paths, leading you to 11B and 22B.
    Step 2: You choose all of the right paths, leading you to 11Z and 22C.
    Step 3: You choose all of the left paths, leading you to 11B and 22Z.
    Step 4: You choose all of the right paths, leading you to 11Z and 22B.
    Step 5: You choose all of the left paths, leading you to 11B and 22C.
    Step 6: You choose all of the right paths, leading you to 11Z and 22Z.

So, in this example, you end up entirely on nodes that end in Z after 6 steps.

Simultaneously start on every node that ends with A. How many steps does it take before you're only on nodes that end with Z?

*/

use std::{collections::HashMap, collections::HashSet, env, error::Error, fs};

use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char, newline},
    combinator::map,
    multi::{many1, separated_list1},
    sequence::{delimited, separated_pair, terminated, tuple},
    IResult,
};

#[derive(Debug)]
enum Direction {
    Left,
    Right,
}

fn parse_directions(input: &str) -> IResult<&str, Vec<Direction>> {
    terminated(
        many1(alt((
            map(char('R'), |_| Direction::Right),
            map(char('L'), |_| Direction::Left),
        ))),
        tuple((newline, newline)),
    )(input)
}

fn parse_maps(input: &str) -> IResult<&str, HashMap<String, (String, String)>> {
    map(
        separated_list1(
            newline,
            separated_pair(
                alpha1,
                tag(" = "),
                delimited(
                    tag("("),
                    separated_pair(alpha1, tag(", "), alpha1),
                    tag(")"),
                ),
            ),
        ),
        |v| {
            v.into_iter()
                .map(|(key, (v1, v2)): (&str, (&str, &str))| {
                    (key.to_string(), (v1.to_string(), v2.to_string()))
                })
                .collect()
        },
    )(input)
}

// Maps to the distance it takes to reach a solution from a given starting
// point.
//
// ATTENTION: This relies on two properties. First, the property that there is
// only one solution for each given starting point. Second, to reach the
// solution again, it takes the same amount of steps as reaching it in the first
// place. Both properties were not covered in the puzzle description.
//
fn possible_distances(
    mut position: String,
    directions: &Vec<Direction>,
    maps: &HashMap<String, (String, String)>,
) -> usize  {
    let mut visited: HashSet<(String, usize)> = HashSet::new();
    let mut solutions: HashSet<(String, usize)> = HashSet::new();
    let mut steps = 0;
    let mut size_visited = 0;

    // Find all possible solutions for this starting point and the distance
    // until this point.
    loop {
        visited.insert((position.clone(), steps % (directions.len())));

        position = match directions[steps % (directions.len())] {
            Direction::Left => maps[&position].0.clone(),
            Direction::Right => maps[&position].1.clone(),
        };
        steps += 1;

        if position.ends_with("Z") {
            solutions.insert((position.clone(), steps));
        }

        if size_visited != visited.len() {
            size_visited = visited.len();
        } else {
            break;
        }
    }

    // This was not part of the description, however it holds true for my puzzle
    // input. Thus I heavily rely on this property.
    assert_eq!(solutions.len(), 1);

    let (position_solution, solution_distance) = solutions.into_iter().nth(0).unwrap();

    position = position_solution.clone();
    steps = solution_distance;

    loop {
        position = match directions[steps % (directions.len())] {
            Direction::Left => maps[&position].0.clone(),
            Direction::Right => maps[&position].1.clone(),
        };
        steps += 1;

        if position == position_solution {
            break;
        }
    }

    // This was also not part of the description, however it holds true for my
    // puzzle input. Thus I heavily rely on this property.
    assert_eq!(solution_distance, steps - solution_distance);
    solution_distance
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day08 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, directions) = parse_directions(&content).unwrap();

    let (rest, maps) = parse_maps(&rest).unwrap();
    assert_eq!(rest, "\n");

    let mut position = "AAA";
    let mut steps = 0;

    while position != "ZZZ" {
        position = match directions[steps % (directions.len())] {
            Direction::Left => &maps[position].0,
            Direction::Right => &maps[position].1,
        };
        steps += 1;
    }

    println!("Answer Part 1: {:?}", steps);

    let positions_ghost: Vec<&String> = maps.keys().filter(|key| key.ends_with("A")).collect();

    let distances: Vec<_> = positions_ghost
        .iter()
        .map(|position| possible_distances((*position).clone(), &directions, &maps))
        .collect();

    let max_distance = distances.iter().max().unwrap();

    let mut steps: usize = *max_distance;
    loop {
        if distances
            .iter()
            .all(|distance| (steps % distance) == 0)
        {
            break;
        }

        steps = steps + max_distance;
    }

    println!("Answer Part 2: {:?}", steps);

    Ok(())
}
