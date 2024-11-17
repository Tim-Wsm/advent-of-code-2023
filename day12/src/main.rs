/*
--- Day 12: Hot Springs ---

You finally reach the hot springs! You can see steam rising from secluded areas
attached to the primary, ornate building.

As you turn to enter, the researcher stops you. "Wait - I thought you were
looking for the hot springs, weren't you?" You indicate that this definitely
looks like hot springs to you.

"Oh, sorry, common mistake! This is actually the onsen! The hot springs are next
door."

You look in the direction the researcher is pointing and suddenly notice the
massive metal helixes towering overhead. "This way!"

It only takes you a few more steps to reach the main gate of the massive
fenced-off area containing the springs. You go through the gate and into a small
administrative building.

"Hello! What brings you to the hot springs today? Sorry they're not very hot
right now; we're having a lava shortage at the moment." You ask about the
missing machine parts for Desert Island.

"Oh, all of Gear Island is currently offline! Nothing is being manufactured at
the moment, not until we get more lava to heat our forges. And our springs. The
springs aren't very springy unless they're hot!"

"Say, could you go up and see why the lava stopped flowing? The springs are too
cold for normal operation, but we should be able to find one springy enough to
launch you up there!"

There's just one problem - many of the springs have fallen into disrepair, so
they're not actually sure which springs would even be safe to use! Worse yet,
their condition records of which springs are damaged (your puzzle input) are
also damaged! You'll need to help them repair the damaged records.

In the giant field just outside, the springs are arranged into rows. For each
row, the condition records show every spring and whether it is operational (.)
or damaged (#). This is the part of the condition records that is itself
damaged; for some springs, it is simply unknown (?) whether the spring is
operational or damaged.

However, the engineer that produced the condition records also duplicated some
of this information in a different format! After the list of springs for a given
row, the size of each contiguous group of damaged springs is listed in the order
those groups appear in the row. This list always accounts for every damaged
spring, and each number is the entire size of its contiguous group (that is,
groups are always separated by at least one operational spring: #### would
always be 4, never 2,2).

So, condition records with no unknown spring conditions might look like this:

#.#.### 1,1,3
.#...#....###. 1,1,3
.#.###.#.###### 1,3,1,6
####.#...#... 4,1,1
#....######..#####. 1,6,5
.###.##....# 3,2,1

However, the condition records are partially damaged; some of the springs'
conditions are actually unknown (?). For example:

???.### 1,1,3
.??..??...?##. 1,1,3
?#?#?#?#?#?#?#? 1,3,1,6
????.#...#... 4,1,1
????.######..#####. 1,6,5
?###???????? 3,2,1

Equipped with this information, it is your job to figure out how many different
arrangements of operational and broken springs fit the given criteria in each
row.

In the first line (???.### 1,1,3), there is exactly one way separate groups of
one, one, and three broken springs (in that order) can appear in that row: the
first three unknown springs must be broken, then operational, then broken (#.#),
making the whole row #.#.###.

The second line is more interesting: .??..??...?##. 1,1,3 could be a total of
four different arrangements. The last ? must always be broken (to satisfy the
final contiguous group of three broken springs), and each ?? must hide exactly
one of the two broken springs. (Neither ?? could be both broken springs or they
would form a single contiguous group of two; if that were true, the numbers
afterward would have been 2,3 instead.) Since each ?? can either be #. or .#,
there are four possible arrangements of springs.

The last line is actually consistent with ten different arrangements! Because
the first number is 3, the first and second ? must both be . (if either were #,
the first number would have to be 4 or higher). However, the remaining run of
unknown spring conditions have many different ways they could hold groups of two
and one broken springs:

?###???????? 3,2,1
.###.##.#...
.###.##..#..
.###.##...#.
.###.##....#
.###..##.#..
.###..##..#.
.###..##...#
.###...##.#.
.###...##..#
.###....##.#

In this example, the number of possible arrangements for each row is:

    ???.### 1,1,3 - 1 arrangement
    .??..??...?##. 1,1,3 - 4 arrangements
    ?#?#?#?#?#?#?#? 1,3,1,6 - 1 arrangement
    ????.#...#... 4,1,1 - 1 arrangement
    ????.######..#####. 1,6,5 - 4 arrangements
    ?###???????? 3,2,1 - 10 arrangements

Adding all of the possible arrangement counts together produces a total of 21
arrangements.

For each row, count all of the different arrangements of operational and broken
springs that meet the given criteria. What is the sum of those counts?

--- Part Two ---

As you look out at the field of springs, you feel like there are way more
springs than the condition records list. When you examine the records, you
discover that they were actually folded up this whole time!

To unfold the records, on each row, replace the list of spring conditions with
five copies of itself (separated by ?) and replace the list of contiguous groups
of damaged springs with five copies of itself (separated by ,).

So, this row:

.# 1

Would become:

.#?.#?.#?.#?.# 1,1,1,1,1

The first line of the above example would become:

???.###????.###????.###????.###????.### 1,1,3,1,1,3,1,1,3,1,1,3,1,1,3

In the above example, after unfolding, the number of possible arrangements for
some rows is now much larger:

    ???.### 1,1,3 - 1 arrangement
    .??..??...?##. 1,1,3 - 16384 arrangements
    ?#?#?#?#?#?#?#? 1,3,1,6 - 1 arrangement
    ????.#...#... 4,1,1 - 16 arrangements
    ????.######..#####. 1,6,5 - 2500 arrangements
    ?###???????? 3,2,1 - 506250 arrangements

After unfolding, adding all of the possible arrangement counts together produces
525152.

Unfold your condition records; what is the new sum of possible arrangement
counts?
*/

use std::{env, error::Error, fs};

use nom::{
    branch::alt,
    character::complete::{char, digit1, newline, space1},
    combinator::{map, map_res},
    multi::{many1, separated_list1},
    sequence::separated_pair,
    IResult,
};

use std::collections::HashSet;

/*--------------------------- Parsing -----------------------------------------*/

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Spring {
    Working,
    Damaged,
}

fn parse_input(input: &str) -> IResult<&str, Vec<(Vec<Option<Spring>>, Vec<u32>)>> {
    separated_list1(
        newline,
        separated_pair(
            many1(alt((
                map(char('.'), |_| Some(Spring::Working)),
                map(char('#'), |_| Some(Spring::Damaged)),
                map(char('?'), |_| None),
            ))),
            space1,
            separated_list1(char(','), map_res(digit1, |d: &str| d.parse::<u32>())),
        ),
    )(input)
}

/*--------------------------- Helper Functions --------------------------------*/

fn unfold(
    list: &Vec<Option<Spring>>,
    condition: &Vec<u32>,
    times: usize,
) -> (Vec<Option<Spring>>, Vec<u32>) {
    assert!(2 <= times);

    let unfolded_list: Vec<Option<Spring>> = std::iter::repeat([list.clone(), vec![None]])
        .take(times - 1)
        .flatten()
        .flatten()
        .chain(list.clone().into_iter())
        .collect();

    let unfolded_condition: Vec<u32> = std::iter::repeat(condition.clone())
        .take(times)
        .flatten()
        .collect();

    (unfolded_list, unfolded_condition)
}

fn clone_and_push(vec: &Vec<u32>, elem: u32) -> Vec<u32> {
    let mut clone: Vec<u32> = Vec::with_capacity(vec.len() + 1);
    clone.extend(vec);
    clone.push(elem);
    clone
}

fn count_rec(
    input: &Vec<Option<Spring>>,
    pos: usize,
    condition: &Vec<u32>,
    arrangement: &Vec<u32>,
    split_block: bool,
    result: usize,
) -> usize {
    /* ---- recursion anchor ------------------------------------------------- */

    // If there is no input left, and the arrangement fits the condition, we
    // have found a possible solution.
    if input.len() <= pos && arrangement == condition {
        return result + 1;
    }
    // Otherwise if the input is empty the arrangement is not a possible
    // solution and is not counted.
    if input.len() <= pos {
        return result;
    }

    /* ---- optimizations for early exit ------------------------------------- */

    // If we still need N new blocks of damaged springs, the input has to be at
    // least 2 N long in the optimal case (i.e. alternating working / damaged
    // springs).
    // ->This is a very coarse grained overapproximation, but cheap to calculate.
    if ((input.len() - pos) / 2) + 1 < condition.len() - arrangement.len() {
        return result;
    }

    // The currently considered "sub"-arrangement has to already satisfy the
    // beginning of the condition. Otherwise this is not a viable solution.

    // if arrangement
    //     .iter()
    //     .zip(condition.iter())
    //     .enumerate()
    //     .any(|(i, (lhs, rhs))| lhs != rhs && (lhs > rhs || arrangement.len() - 1 > i))
    // {
    //     return result;
    // }
    // -> The following is the slightly faster variant of this.
    if 0 < arrangement.len() {
        for i in 0..(arrangement.len() - 1) {
            if arrangement[i] != condition[i] {
                return result;
            }
        }
        if condition[arrangement.len() - 1] < arrangement[arrangement.len() - 1] {
            return result;
        }
    }

    /* ---- recursion step --------------------------------------------------- */

    match input[pos] {
        Some(Spring::Working) => {
            // found a working spring -> split the current block
            count_rec(input, pos + 1, condition, arrangement, true, result)
        }
        Some(Spring::Damaged) => {
            // found a damaged spring
            // -> if previous spring was working create a new block
            // -> increase the size of the current block by 1
            let mut new_arrangement = if split_block {
                clone_and_push(arrangement, 0)
            } else {
                arrangement.clone()
            };
            if let Some(last) = new_arrangement.last_mut() {
                *last = *last + 1;
            }
            count_rec(input, pos + 1, condition, &new_arrangement, false, result)
        }
        None => {
            // state of spring is unknown
            // -> do both the steps for working and damaged spring and add the results
            let res_working = count_rec(input, pos + 1, condition, arrangement, true, result);

            let mut new_arrangement = if split_block {
                clone_and_push(arrangement, 0)
            } else {
                arrangement.clone()
            };
            if let Some(last) = new_arrangement.last_mut() {
                *last = *last + 1;
            }
            count_rec(
                input,
                pos + 1,
                condition,
                &new_arrangement,
                false,
                res_working,
            )
        }
    }
}

fn count_loop(input: &Vec<Option<Spring>>, condition: &Vec<u32>) -> usize {
    //let mut queue: Vec<(usize, Vec<u32>, bool)> = vec![(0, vec![], true)];
    let mut queue: Vec<(usize, Vec<u32>, bool)> = Vec::with_capacity(100);
    queue.push((0, vec![], true));
    let mut count = 0;

    while let Some((pos, arrangement, prev_was_working)) = queue.pop() {
        let mut next = match input[pos] {
            Some(Spring::Working) => {
                // found a working spring -> split the current block
                vec![(pos + 1, arrangement, true)]
            }
            Some(Spring::Damaged) => {
                // found a damaged spring
                // -> if previous spring was working create a new block
                // -> increase the size of the current block by 1

                let mut new_arrangement = if prev_was_working {
                    clone_and_push(&arrangement, 0)
                } else {
                    arrangement.clone()
                };
                if let Some(last) = new_arrangement.last_mut() {
                    *last = *last + 1;
                };

                vec![(pos + 1, new_arrangement, false)]
            }
            None => {
                // state of spring is unknown
                // -> do both the steps for working and damaged spring and add the results
                let mut arrangement_w_damaged = if prev_was_working {
                    clone_and_push(&arrangement, 0)
                } else {
                    arrangement.clone()
                };
                if let Some(last) = arrangement_w_damaged.last_mut() {
                    *last = *last + 1;
                };
                vec![
                    (pos + 1, arrangement, true),
                    (pos + 1, arrangement_w_damaged, false),
                ]
            }
        };

        // order all solutions ot the front
        let split_index = itertools::partition(&mut next, |(pos, arrangement, _)| {
            input.len() <= *pos && arrangement == condition
        });

        // add number of solutions to the list
        count = count + split_index;

        // remove all non viable arrangements
        let next: Vec<(usize, Vec<u32>, bool)> = next
            .into_iter()
            // remove all solutions found in this iteration
            .skip(split_index)
            // remove all non viable arrangements
            .filter(|(pos, _, _)| *pos < input.len())
            .filter(|(pos, arrangement, _)| {
                condition.len() - arrangement.len() <= (input.len() - *pos) / 2 + 1
            })
            .filter(|(_, arrangement, _)| {
                arrangement
                    .iter()
                    .zip(condition.iter())
                    .enumerate()
                    .all(|(i, (lhs, rhs))| lhs == rhs || (lhs <= rhs && arrangement.len() - 1 <= i))
            })
            .collect();

        queue.extend(next);
    }

    count
}

fn count_opt(input: &Vec<Option<Spring>>, condition: &Vec<u32>) -> usize {
    let arrangements =
        (0..input.len()).into_iter().fold(
            vec![(vec![], true, 1)],
            |arrangements: Vec<(Vec<u32>, bool, usize)>, pos| {
                // concretize current position of input and extend arrangements
                // accordingly
                let extended_arrangements: Vec<_> = arrangements
                    .into_iter()
                    .flat_map(|(arrangement, prev_working, count)| match input[pos] {
                        Some(Spring::Working) =>
                        // found a working spring -> split the current block
                        {
                            vec![(arrangement, true, count)]
                        }
                        Some(Spring::Damaged) => {
                            // found a damaged spring
                            // -> if previous spring was working create a new block
                            // -> increase the size of the current block by 1
                            let mut arrangement_with_damaged = if prev_working {
                                clone_and_push(&arrangement, 0)
                            } else {
                                arrangement
                            };
                            if let Some(last) = arrangement_with_damaged.last_mut() {
                                *last = *last + 1;
                            }
                            vec![(arrangement_with_damaged, false, count)]
                        }
                        None => {
                            // state of spring is unknown
                            // -> do both the steps for working and damaged spring and add the results
                            let mut arrangement_with_damaged = if prev_working {
                                clone_and_push(&arrangement, 0)
                            } else {
                                arrangement.clone()
                            };
                            if let Some(last) = arrangement_with_damaged.last_mut() {
                                *last = *last + 1;
                            }
                            vec![
                                (arrangement, true, count),
                                (arrangement_with_damaged, false, count),
                            ]
                        }
                    })
                    .collect();

                // combine arrangements that are the same and increase their count
                let compined_arrangements: Vec<_> = extended_arrangements
                    .iter()
                    // first collect as hashset to remove duplicates
                    .map(|(arrangement, prev_working, _)| (arrangement, prev_working))
                    .collect::<HashSet<_>>()
                    .into_iter()
                    // then sum the count of the arrangements that are the same
                    .map(|(arrangement, prev_working)| {
                        let count = extended_arrangements
                            .iter()
                            .filter_map(|(other_arrangement, other_prev_working, count)| {
                                if arrangement == other_arrangement
                                    && prev_working == other_prev_working
                                {
                                    Some(count)
                                } else {
                                    None
                                }
                            })
                            .sum();
                        (arrangement.clone(), *prev_working, count)
                    })
                    .collect();

                // remove all arrangements that do not lead to a valid solution
                compined_arrangements
                    .into_iter()
                    .filter(|(arrangement, _, _)| {
                        condition.len() - arrangement.len() <= (input.len() - pos) / 2 + 1
                    })
                    .filter(|(arrangement, _, _)| {
                        arrangement.iter().zip(condition.iter()).enumerate().all(
                            |(i, (lhs, rhs))| {
                                lhs == rhs || (lhs <= rhs && arrangement.len() - 1 <= i)
                            },
                        )
                    })
                    .collect()
            },
        );

    // remove all arrangements that are no solution and sum up their counts
    arrangements
        .into_iter()
        .filter(|(arrangement, _, _)| arrangement == condition)
        .map(|(_, _, count)| count)
        .sum()
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day12 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, input) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    let sum_num_possible_arrangements: usize = input
        .clone()
        .into_iter()
        .map(|(list, condition)| count_rec(&list, 0, &condition, &vec![], true, 0))
        .sum();

    println!(
        "Answer Part 1: {:?} (recursive solution)",
        sum_num_possible_arrangements
    );

    let sum_num_possible_arrangements: usize = input
        .clone()
        .into_iter()
        .map(|(list, condition)| count_loop(&list, &condition))
        .sum();

    println!(
        "Answer Part 1: {:?} (loop solution)",
        sum_num_possible_arrangements
    );

    let sum_num_possible_arrangements: usize = input
        .clone()
        .into_iter()
        .map(|(list, condition)| count_opt(&list, &condition))
        .sum();

    println!(
        "Answer Part 1: {:?} (best solution)",
        sum_num_possible_arrangements
    );

    let sum_num_possible_arrangements_repeated: usize = input
        .clone()
        .into_iter()
        .map(|(list, condition)| unfold(&list, &condition, 5))
        .map(|(list, condition)| count_opt(&list, &condition))
        .sum();

    println!(
        "Answer Part 2: {:?}",
        sum_num_possible_arrangements_repeated
    );

    Ok(())
}
