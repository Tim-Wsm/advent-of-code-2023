/*
You take the boat and find the gardener right where you were told he would be:
managing a giant "garden" that looks more to you like a farm.

"A water source? Island Island is the water source!" You point out that Snow
Island isn't receiving any water.

"Oh, we had to stop the water because we ran out of sand to filter it with!
Can't make snow with dirty water. Don't worry, I'm sure we'll get more sand
soon; we only turned off the water a few days... weeks... oh no." His face sinks
into a look of horrified realization.

"I've been so busy making sure everyone here has food that I completely forgot
to check why we stopped getting more sand! There's a ferry leaving soon that is
headed over in that direction - it's much faster than your boat. Could you
please go check it out?"

You barely have time to agree to this request when he brings up another. "While
you wait for the ferry, maybe you can help us with our food production problem.
The latest Island Island Almanac just arrived and we're having trouble making
sense of it."

The almanac (your puzzle input) lists all of the seeds that need to be planted.
It also lists what type of soil to use with each kind of seed, what type of
fertilizer to use with each kind of soil, what type of water to use with each
kind of fertilizer, and so on. Every type of seed, soil, fertilizer and so on is
identified with a number, but numbers are reused by each category - that is,
soil 123 and fertilizer 123 aren't necessarily related to each other.

For example:

seeds: 79 14 55 13

seed-to-soil map:
50 98 2
52 50 48

soil-to-fertilizer map:
0 15 37
37 52 2
39 0 15

fertilizer-to-water map:
49 53 8
0 11 42
42 0 7
57 7 4

water-to-light map:
88 18 7
18 25 70

light-to-temperature map:
45 77 23
81 45 19
68 64 13

temperature-to-humidity map:
0 69 1
1 0 69

humidity-to-location map:
60 56 37
56 93 4

The almanac starts by listing which seeds need to be planted: seeds 79, 14, 55,
and 13.

The rest of the almanac contains a list of maps which describe how to convert
numbers from a source category into numbers in a destination category. That is,
the section that starts with seed-to-soil map: describes how to convert a seed
number (the source) to a soil number (the destination). This lets the gardener
and his team know which soil to use with which seeds, which water to use with
which fertilizer, and so on.

Rather than list every source number and its corresponding destination number
one by one, the maps describe entire ranges of numbers that can be converted.
Each line within a map contains three numbers: the destination range start, the
source range start, and the range length.

Consider again the example seed-to-soil map:

50 98 2
52 50 48

The first line has a destination range start of 50, a source range start of 98,
and a range length of 2. This line means that the source range starts at 98 and
contains two values: 98 and 99. The destination range is the same length, but it
starts at 50, so its two values are 50 and 51. With this information, you know
that seed number 98 corresponds to soil number 50 and that seed number 99
corresponds to soil number 51.

The second line means that the source range starts at 50 and contains 48 values:
50, 51, ..., 96, 97. This corresponds to a destination range starting at 52 and
also containing 48 values: 52, 53, ..., 98, 99. So, seed number 53 corresponds
to soil number 55.

Any source numbers that aren't mapped correspond to the same destination number.
So, seed number 10 corresponds to soil number 10.

So, the entire list of seed numbers and their corresponding soil numbers looks
like this:

seed  soil
0     0
1     1
...   ...
48    48
49    49
50    52
51    53
...   ...
96    98
97    99
98    50
99    51

With this map, you can look up the soil number required for each initial seed
number:

- Seed number 79 corresponds to soil number 81.
- Seed number 14 corresponds to soil number 14.
- Seed number 55 corresponds to soil number 57.
- Seed number 13 corresponds to soil number 13.

The gardener and his team want to get started as soon as possible, so they'd
like to know the closest location that needs a seed. Using these maps, find the
lowest location number that corresponds to any of the initial seeds. To do this,
you'll need to convert each seed number through other categories until you can
find its corresponding location number. In this example, the corresponding types
are:

- Seed 79, soil 81, fertilizer 81, water 81, light 74, temperature 78, humidity
  78, location 82.
- Seed 14, soil 14, fertilizer 53, water 49, light 42, temperature 42, humidity
  43, location 43.
- Seed 55, soil 57, fertilizer 57, water 53, light 46, temperature 82, humidity
  82, location 86.
- Seed 13, soil 13, fertilizer 52, water 41, light 34, temperature 34, humidity
  35, location 35.

So, the lowest location number in this example is 35.

What is the lowest location number that corresponds to any of the initial seed
numbers?

--- Part Two ---

Everyone will starve if you only plant such a small number of seeds. Re-reading
the almanac, it looks like the seeds: line actually describes ranges of seed
numbers.

The values on the initial seeds: line come in pairs. Within each pair, the first
value is the start of the range and the second value is the length of the range.
So, in the first line of the example above:

seeds: 79 14 55 13

This line describes two ranges of seed numbers to be planted in the garden. The
first range starts with seed number 79 and contains 14 values: 79, 80, ..., 91,
92. The second range starts with seed number 55 and contains 13 values: 55, 56,
..., 66, 67.

Now, rather than considering four seed numbers, you need to consider a total of
27 seed numbers.

In the above example, the lowest location number can be obtained from seed
number 82, which corresponds to soil 84, fertilizer 84, water 84, light 77,
temperature 45, humidity 46, and location 46. So, the lowest location number is
46.

Consider all of the initial seed numbers listed in the ranges on the first line
of the almanac. What is the lowest location number that corresponds to any of
the initial seed numbers?
*/

use std::{collections::HashSet, env, error::Error, fs};

use nom::{
    bytes::complete::tag,
    character::complete::{alpha1, digit1, newline, space1},
    combinator::map,
    multi::{many1, separated_list1},
    sequence::{delimited, terminated, tuple},
    IResult,
};

use rayon::prelude::*;

#[derive(PartialEq, Eq, Hash, Debug)]
struct Range {
    start: u32,
    end: u32,
}

impl Range {
    fn contains(&self, input: u32) -> bool {
        self.start <= input && input <= self.end
    }

    fn val_to_offset(&self, input: u32) -> u32 {
        assert!(self.start <= input && input <= self.end);
        input - self.start
    }

    fn offset_to_val(&self, offset: u32) -> u32 {
        assert!(offset <= (self.end - self.start));
        self.start + offset
    }
}

#[derive(Debug)]
struct XtoYMap {
    name_in: String,
    name_out: String,
    // first range is the input range, second range is the output range
    // WATCH OUT: this is swapped when compared to the input.txt
    mappings: HashSet<(Range, Range)>,
}

impl XtoYMap {
    fn maps_to(&self, input: u32) -> u32 {
        let applicable_ranges = self
            .mappings
            .iter()
            .filter(|(in_range, _out_range)| in_range.contains(input))
            .collect::<Vec<_>>();

        match applicable_ranges.len() {
            0 => input,
            1 => {
                let (in_range, out_range) = applicable_ranges[0];
                out_range.offset_to_val(in_range.val_to_offset(input))
            }
            _ => panic!(
                "{}-to-{} more than one applicable range for {}",
                self.name_in, self.name_out, input
            ),
        }
    }
}

fn parse_seeds(input: &str) -> IResult<&str, Vec<u32>> {
    map(
        delimited(
            tag("seeds: "),
            separated_list1(space1, digit1),
            many1(newline),
        ),
        |v| v.into_iter().map(|i: &str| i.parse().unwrap()).collect(),
    )(input)
}

fn parse_map(input: &str) -> IResult<&str, XtoYMap> {
    let (i, (name_in, _, name_out)) = terminated(
        terminated(tuple((alpha1, tag("-to-"), alpha1)), tag(" map:")),
        newline,
    )(input)?;
    let (i, mappings) = map(
        separated_list1(newline, tuple((digit1, space1, digit1, space1, digit1))),
        |v| {
            v.into_iter()
                .map(
                    |(out_start_str, _, in_start_str, _, step_str): (
                        &str,
                        &str,
                        &str,
                        &str,
                        &str,
                    )| {
                        let out_start: u32 = out_start_str.parse().unwrap();
                        let in_start: u32 = in_start_str.parse().unwrap();
                        let step: u32 = step_str.parse().unwrap();
                        let out_range = Range {
                            start: out_start,
                            end: out_start + step - 1,
                        };
                        let in_range = Range {
                            start: in_start,
                            end: in_start + step - 1,
                        };
                        // the position of in and out is swapped in the model
                        // when compared to the input
                        (in_range, out_range)
                    },
                )
                .collect::<HashSet<_>>()
        },
    )(i)?;

    let (i, _) = many1(newline)(i)?;

    Ok((
        i,
        XtoYMap {
            name_in: String::from(name_in),
            name_out: String::from(name_out),
            mappings,
        },
    ))
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day05 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, seeds) = parse_seeds(&content).unwrap();

    let (rest, seed_to_soil_map) = parse_map(rest).unwrap();
    let (rest, soil_to_fertilizer_map) = parse_map(rest).unwrap();
    let (rest, fertilizer_to_water_map) = parse_map(rest).unwrap();
    let (rest, water_to_light_map) = parse_map(rest).unwrap();
    let (rest, light_to_temperature_map) = parse_map(rest).unwrap();
    let (rest, temperature_to_humidity_map) = parse_map(rest).unwrap();
    let (rest, humidity_to_location_map) = parse_map(rest).unwrap();

    assert_eq!(rest, "");

    let locations: Vec<u32> = seeds
        .iter()
        .map(|seed| seed_to_soil_map.maps_to(*seed))
        .map(|soil| soil_to_fertilizer_map.maps_to(soil))
        .map(|fertilizer| fertilizer_to_water_map.maps_to(fertilizer))
        .map(|water| water_to_light_map.maps_to(water))
        .map(|light| light_to_temperature_map.maps_to(light))
        .map(|temperature| temperature_to_humidity_map.maps_to(temperature))
        .map(|humidity| humidity_to_location_map.maps_to(humidity))
        .collect();

    println!("Answer Part 1: {:?}", locations.iter().min());

    // This could be implemented with arithmetics on ranges. However brutforce
    // works as well.
    let min_location_with_ranges: Option<u32> = seeds
        .chunks(2)
        .map(|raw_range| (raw_range[0])..=(raw_range[0] + raw_range[1]))
        .flatten()
        .collect::<Vec<_>>()
        .into_par_iter()
        .map(|seed| seed_to_soil_map.maps_to(seed))
        .map(|soil| soil_to_fertilizer_map.maps_to(soil))
        .map(|fertilizer| fertilizer_to_water_map.maps_to(fertilizer))
        .map(|water| water_to_light_map.maps_to(water))
        .map(|light| light_to_temperature_map.maps_to(light))
        .map(|temperature| temperature_to_humidity_map.maps_to(temperature))
        .map(|humidity| humidity_to_location_map.maps_to(humidity))
        .min();

    println!("Answer Part 2: {:?}", min_location_with_ranges);

    Ok(())
}
