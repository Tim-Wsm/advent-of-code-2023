/*
--- Day 1: Trebuchet?! ---

Something is wrong with global snow production, and you've been selected to take
a look. The Elves have even given you a map; on it, they've used stars to mark
the top fifty locations that are likely to be having problems.

You've been doing this long enough to know that to restore snow operations, you
need to check all fifty stars by December 25th.

Collect stars by solving puzzles. Two puzzles will be made available on each day
in the Advent calendar; the second puzzle is unlocked when you complete the
first. Each puzzle grants one star. Good luck!

You try to ask why they can't just use a weather machine ("not powerful enough")
and where they're even sending you ("the sky") and why your map looks mostly
blank ("you sure ask a lot of questions") and hang on did you just say the sky
("of course, where do you think snow comes from") when you realize that the
Elves are already loading you into a trebuchet ("please hold still, we need to
strap you in").

As they're making the final adjustments, they discover that their calibration
document (your puzzle input) has been amended by a very young Elf who was
apparently just excited to show off her art skills. Consequently, the Elves are
having trouble reading the values on the document.

The newly-improved calibration document consists of lines of text; each line
originally contained a specific calibration value that the Elves now need to
recover. On each line, the calibration value can be found by combining the first
digit and the last digit (in that order) to form a single two-digit number.

For example:

1abc2
pqr3stu8vwx
a1b2c3d4e5f
treb7uchet

In this example, the calibration values of these four lines are 12, 38, 15, and
77. Adding these together produces 142.

Consider your entire calibration document. What is the sum of all of the
calibration values?
*/

use std::env;
use std::fs;

use std::error::Error;

fn part_one() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day01 FILE");

    let contents = fs::read_to_string(&args[1])?;

    let sum = contents
        .lines()
        .into_iter()
        .filter(|line| 1 <= line.len())
        .map(|line| {
            let pos_first_digit = line.find(|c: char| c.is_digit(10)).unwrap();
            let first_digit = line[pos_first_digit..pos_first_digit + 1].to_string();
            let pos_last_digit = line.rfind(|c: char| c.is_digit(10)).unwrap();
            let last_digit = line[pos_last_digit..pos_last_digit + 1].to_string();
            format!("{}{}", first_digit, last_digit)
                .parse::<i32>()
                .unwrap()
        })
        .sum::<i32>();

    println!("sum part one: {:?}", sum);

    Ok(())
}

/*
Your calculation isn't quite right. It looks like some of the digits are actually spelled out with
letters: one, two, three, four, five, six, seven, eight, and nine also count as valid "digits".

Equipped with this new information, you now need to find the real first and last digit on each
line. For example:

two1nine
eightwothree
abcone2threexyz
xtwone3four
4nineeightseven2
zoneight234
7pqrstsixteen

In this example, the calibration values are 29, 83, 13, 24, 42, 14, and 76. Adding these together
produces 281.

What is the sum of all of the calibration values?
*/

#[repr(i32)]
#[derive(Clone, Copy)]
enum DigitKind {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
    Seven = 7,
    Eight = 8,
    Nine = 9,
    RealDigit,
}

fn first_digit(line: String) -> Result<i32, std::num::ParseIntError> {
    let mut digits_as_str: Vec<_> = [
        (line.find("one"), DigitKind::One),
        (line.find("two"), DigitKind::Two),
        (line.find("three"), DigitKind::Three),
        (line.find("four"), DigitKind::Four),
        (line.find("five"), DigitKind::Five),
        (line.find("six"), DigitKind::Six),
        (line.find("seven"), DigitKind::Seven),
        (line.find("eight"), DigitKind::Eight),
        (line.find("nine"), DigitKind::Nine),
        (line.find(|c: char| c.is_digit(10)), DigitKind::RealDigit),
    ]
    .into_iter()
    .filter_map(|(pos_opt, num)| {
        if let Some(pos) = pos_opt {
            Some((pos, num))
        } else {
            None
        }
    })
    .collect();

    digits_as_str.sort_by(|(pos_a, _), (pos_b, _)| pos_a.cmp(pos_b));

    match digits_as_str.first() {
        Some(&(pos, DigitKind::RealDigit)) => line[pos..pos + 1].to_string().parse::<i32>(),
        Some(&(_, digit)) => Ok(digit as i32),
        _ => Ok(0),
    }
}

fn last_digit(line: String) -> Result<i32, std::num::ParseIntError> {
    let mut digits_as_str: Vec<_> = [
        (line.rfind("one"), DigitKind::One),
        (line.rfind("two"), DigitKind::Two),
        (line.rfind("three"), DigitKind::Three),
        (line.rfind("four"), DigitKind::Four),
        (line.rfind("five"), DigitKind::Five),
        (line.rfind("six"), DigitKind::Six),
        (line.rfind("seven"), DigitKind::Seven),
        (line.rfind("eight"), DigitKind::Eight),
        (line.rfind("nine"), DigitKind::Nine),
        (line.rfind(|c: char| c.is_digit(10)), DigitKind::RealDigit),
    ]
    .into_iter()
    .filter_map(|(pos_opt, num)| {
        if let Some(pos) = pos_opt {
            Some((pos, num))
        } else {
            None
        }
    })
    .collect();

    digits_as_str.sort_by(|(pos_a, _), (pos_b, _)| pos_a.cmp(pos_b));

    match digits_as_str.last() {
        Some(&(pos, DigitKind::RealDigit)) => line[pos..pos + 1].to_string().parse::<i32>(),
        Some(&(_, digit)) => Ok(digit as i32),
        _ => Ok(0),
    }
}

fn part_two() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day01 FILE");

    let contents = fs::read_to_string(&args[1])?;

    let sum = contents
        .lines()
        .into_iter()
        .filter(|line| 1 <= line.len())
        .map(|line| {
            format!(
                "{}{}",
                first_digit(line.to_string()).unwrap(),
                last_digit(line.to_string()).unwrap()
            )
            .parse::<i32>()
            .unwrap()
        })
        .sum::<i32>();

    println!("sum part two: {:?}", sum);

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    part_one()?;
    part_two()
}
