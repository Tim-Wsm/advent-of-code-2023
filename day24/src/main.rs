/*
--- Day 24: Never Tell Me The Odds ---

It seems like something is going wrong with the snow-making process. Instead of
forming snow, the water that's been absorbed into the air seems to be forming
hail!

Maybe there's something you can do to break up the hailstones?

Due to strong, probably-magical winds, the hailstones are all flying through the
air in perfectly linear trajectories. You make a note of each hailstone's
position and velocity (your puzzle input). For example:

19, 13, 30 @ -2,  1, -2
18, 19, 22 @ -1, -1, -2
20, 25, 34 @ -2, -2, -4
12, 31, 28 @ -1, -2, -1
20, 19, 15 @  1, -5, -3

Each line of text corresponds to the position and velocity of a single
hailstone. The positions indicate where the hailstones are right now (at time
0). The velocities are constant and indicate exactly how far each hailstone will
move in one nanosecond.

Each line of text uses the format px py pz @ vx vy vz. For instance, the
hailstone specified by 20, 19, 15 @ 1, -5, -3 has initial X position 20, Y
position 19, Z position 15, X velocity 1, Y velocity -5, and Z velocity -3.
After one nanosecond, the hailstone would be at 21, 14, 12.

Perhaps you won't have to do anything. How likely are the hailstones to collide
with each other and smash into tiny ice crystals?

To estimate this, consider only the X and Y axes; ignore the Z axis. Looking
forward in time, how many of the hailstones' paths will intersect within a test
area? (The hailstones themselves don't have to collide, just test for
intersections between the paths they will trace.)

In this example, look for intersections that happen with an X and Y position
each at least 7 and at most 27; in your actual data, you'll need to check a much
larger test area. Comparing all pairs of hailstones' future paths produces the
following results:

Hailstone A: 19, 13, 30 @ -2, 1, -2
Hailstone B: 18, 19, 22 @ -1, -1, -2
Hailstones' paths will cross inside the test area (at x=14.333, y=15.333).

Hailstone A: 19, 13, 30 @ -2, 1, -2
Hailstone B: 20, 25, 34 @ -2, -2, -4
Hailstones' paths will cross inside the test area (at x=11.667, y=16.667).

Hailstone A: 19, 13, 30 @ -2, 1, -2
Hailstone B: 12, 31, 28 @ -1, -2, -1
Hailstones' paths will cross outside the test area (at x=6.2, y=19.4).

Hailstone A: 19, 13, 30 @ -2, 1, -2
Hailstone B: 20, 19, 15 @ 1, -5, -3
Hailstones' paths crossed in the past for hailstone A.

Hailstone A: 18, 19, 22 @ -1, -1, -2
Hailstone B: 20, 25, 34 @ -2, -2, -4
Hailstones' paths are parallel; they never intersect.

Hailstone A: 18, 19, 22 @ -1, -1, -2
Hailstone B: 12, 31, 28 @ -1, -2, -1
Hailstones' paths will cross outside the test area (at x=-6, y=-5).

Hailstone A: 18, 19, 22 @ -1, -1, -2
Hailstone B: 20, 19, 15 @ 1, -5, -3
Hailstones' paths crossed in the past for both hailstones.

Hailstone A: 20, 25, 34 @ -2, -2, -4
Hailstone B: 12, 31, 28 @ -1, -2, -1
Hailstones' paths will cross outside the test area (at x=-2, y=3).

Hailstone A: 20, 25, 34 @ -2, -2, -4
Hailstone B: 20, 19, 15 @ 1, -5, -3
Hailstones' paths crossed in the past for hailstone B.

Hailstone A: 12, 31, 28 @ -1, -2, -1
Hailstone B: 20, 19, 15 @ 1, -5, -3
Hailstones' paths crossed in the past for both hailstones.

So, in this example, 2 hailstones' future paths cross inside the boundaries of
the test area.

However, you'll need to search a much larger test area if you want to see if any
hailstones might collide. Look for intersections that happen with an X and Y
position each at least 200000000000000 and at most 400000000000000. Disregard
the Z axis entirely.

Considering only the X and Y axes, check all pairs of hailstones' future paths
for intersections. How many of these intersections occur within the test area?
*/

use std::{env, error::Error, fs, sync, thread};

use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{digit1, newline, space0},
    combinator::{map, map_res},
    multi::separated_list1,
    sequence::{pair, separated_pair, tuple},
    IResult,
};

use itertools::*;

//TODO: restrict scope
use eqsolver::multivariable::MultiVarNewtonFD;
use eqsolver::nalgebra::DVector;

use rand::prelude::*;
use rand::seq::SliceRandom;
use rand::thread_rng;

/*--------------------------- Model -------------------------------------------*/

const EPSILON: f64 = 0.000001;

fn approx_eq(x: f64, y: f64) -> bool {
    -EPSILON < x - y && x - y < EPSILON
}

#[derive(Debug, Clone, Copy)]
struct Position {
    x: f64,
    y: f64,
    z: f64,
}

#[derive(Debug, Clone, Copy)]
struct Velocity {
    x: f64,
    y: f64,
    z: f64,
}

#[derive(Debug, Clone, Copy)]
struct Hailstone {
    position: Position,
    velocity: Velocity,
}

impl Hailstone {
    fn approx_eq(&self, other: &Self) -> bool {
        approx_eq(self.position.x, other.position.x)
            && approx_eq(self.position.y, other.position.y)
            && approx_eq(self.position.z, other.position.z)
            && approx_eq(self.velocity.x, other.velocity.x)
            && approx_eq(self.velocity.y, other.velocity.y)
            && approx_eq(self.velocity.z, other.velocity.z)
    }

    // implementation follows
    // https://en.wikipedia.org/wiki/Line%E2%80%93line_intersection section
    // "Given two points on each line segment"
    fn intersect_x_y(&self, other: &Self) -> Option<Position> {
        let x1 = self.position.x;
        let x2 = self.position.x + self.velocity.x;
        let x3 = other.position.x;
        let x4 = other.position.x + other.velocity.x;
        let y1 = self.position.y;
        let y2 = self.position.y + self.velocity.y;
        let y3 = other.position.y;
        let y4 = other.position.y + other.velocity.y;

        let u = -((x1 - x2) * (y1 - y3) - (y1 - y2) * (x1 - x3))
            / ((x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4));

        Some(Position {
            x: x3 + u * (x4 - x3),
            y: y3 + u * (y4 - y3),
            z: 0.0,
        })
    }

    fn hits(&self, other: &Self) -> bool {
        if self.approx_eq(&other) {
            return true;
        }

        enum Hit {
            None,
            Some(f64),
            Continuous,
        }

        let time = |p1: f64, v1: f64, p2: f64, v2: f64| {
            if approx_eq(v1, v2) && approx_eq(p1, p2) {
                Hit::Continuous
            } else if approx_eq(v1, v2) && !approx_eq(p1, p2) {
                Hit::None
            } else {
                Hit::Some((p2 - p1) / (v1 - v2))
            }
        };

        let time_x_opt = time(
            self.position.x,
            self.velocity.x,
            other.position.x,
            other.velocity.x,
        );
        let time_y_opt = time(
            self.position.y,
            self.velocity.y,
            other.position.y,
            other.velocity.y,
        );
        let time_z_opt = time(
            self.position.z,
            self.velocity.z,
            other.position.z,
            other.velocity.z,
        );

        match (time_x_opt, time_y_opt, time_z_opt) {
            (Hit::None, _, _) | (_, Hit::None, _) | (_, _, Hit::None) => false,
            (Hit::Continuous, Hit::Continuous, _)
            | (Hit::Continuous, _, Hit::Continuous)
            | (_, Hit::Continuous, Hit::Continuous) => true,
            (Hit::Some(x), Hit::Some(y), Hit::Continuous) => approx_eq(x, y),
            (Hit::Continuous, Hit::Some(y), Hit::Some(z)) => approx_eq(y, z),
            (Hit::Some(x), Hit::Continuous, Hit::Some(z)) => approx_eq(x, z),
            (Hit::Some(x), Hit::Some(y), Hit::Some(z)) => approx_eq(x, y) && approx_eq(x, z),
        }
    }
}

/*--------------------------- Parsing -----------------------------------------*/

fn parse_position(input: &str) -> IResult<&str, Position> {
    map_res(
        tuple((digit1, tag(", "), digit1, tag(", "), digit1)),
        |(x_str, _, y_str, _, z_str): (&str, &str, &str, &str, &str)| {
            Ok::<Position, std::num::ParseIntError>(Position {
                x: x_str.parse::<usize>()? as f64,
                y: y_str.parse::<usize>()? as f64,
                z: z_str.parse::<usize>()? as f64,
            })
        },
    )(input)
}

fn isize1(input: &str) -> IResult<&str, isize> {
    map_res(
        pair(alt((tag("-"), space0)), digit1),
        |(sign, digit_str): (&str, &str)| match sign {
            " " | "" => Ok::<isize, std::num::ParseIntError>(digit_str.parse::<isize>()?),
            "-" => Ok::<isize, std::num::ParseIntError>(-digit_str.parse::<isize>()?),
            _ => unreachable!(),
        },
    )(input)
}

fn parse_velocity(input: &str) -> IResult<&str, Velocity> {
    map(
        tuple((isize1, tag(", "), isize1, tag(", "), isize1)),
        |(x, _, y, _, z): (isize, &str, isize, &str, isize)| Velocity {
            x: x as f64,
            y: y as f64,
            z: z as f64,
        },
    )(input)
}

fn parse_input(input: &str) -> IResult<&str, Vec<Hailstone>> {
    separated_list1(
        newline,
        map(
            separated_pair(parse_position, tag(" @ "), parse_velocity),
            |(position, velocity)| Hailstone { position, velocity },
        ),
    )(input)
}

/*--------------------------- Helper Functions --------------------------------*/

fn try_find_stone(hailstorm: &Vec<Hailstone>) -> Option<Hailstone> {
    const SAMPLE_SIZE: usize = 4;
    let mut hailstorm: Vec<_> = hailstorm.clone();
    hailstorm.shuffle(&mut thread_rng());
    let hailstorm: Vec<_> = hailstorm.clone().into_iter().take(SAMPLE_SIZE).collect();

    let diff = |n1: f64, n2: f64| {
        const BOUND: f64 = 1.0;
        const MIN: f64 = 0.000001;

        if BOUND <= f64::abs(n1 - n2) {
            return 0.0;
        }

        if f64::abs(n1 - n2) <= MIN {
            return BOUND / MIN;
        }

        BOUND / f64::abs(n1 - n2)
    };

    // this is a funtion that has the correct solution as it's root (i.e. f(solution) = 0)
    // for details see math_reasoning.org
    let axis = |n1: f64, p1: f64, v1: f64, n2: f64, p2: f64, v2: f64, n3: f64, p3: f64, v3: f64| {
        (n3 * v3 + p3 - n1 * v1 - p1) * (n2 - n1) - (n2 * v2 + p2 - n1 * v1 - p1) * (n3 - n1)
    };

    let f = |n: DVector<f64>| {
        let equations: Vec<f64> = hailstorm
            .iter()
            .enumerate()
            .map(|(h1_id, h1)| {
                let (n1, p1, v1) = (n[h1_id].clone(), h1.position, h1.velocity);

                (0..hailstorm.len() / 2)
                    .filter(|base| (base * 2) != h1_id && (base * 2 + 1) != h1_id)
                    .map(|base| {
                        let (h2_id, h3_id) = (base * 2, base * 2 + 1);
                        let (h2, h3) = (hailstorm[h2_id], hailstorm[h3_id]);

                        let (n2, p2, v2) = (n[h2_id].clone(), h2.position, h2.velocity);
                        let (n3, p3, v3) = (n[h3_id].clone(), h3.position, h3.velocity);
                        vec![
                            axis(n1, p1.x, v1.x, n2, p2.x, v2.x, n3, p3.x, v3.x),
                            axis(n1, p1.y, v1.y, n2, p2.y, v2.y, n3, p3.y, v3.y),
                            axis(n1, p1.z, v1.z, n2, p2.z, v2.z, n3, p3.z, v3.z),
                            diff(n1, n2),
                            diff(n1, n3),
                        ]
                        .into_iter()
                        .map(f64::abs)
                        .sum::<f64>()
                    })
                    .sum::<f64>()
            })
            .collect();

        DVector::from_column_slice(&equations)
    };

    // instantiate the initial guess with random numbers
    const UPPER_BOUND: usize = 10000000;
    let mut rng = thread_rng();
    let start_values: Vec<f64> = (1..=hailstorm.len())
        .map(|_| (rng.gen_range(0..UPPER_BOUND)) as f64)
        .collect();

    // find the root of f usning the mulitivariant version of the newton algorithm
    let solutions = match MultiVarNewtonFD::new(f)
        // increase iteration count
        .with_itermax(1000000)
        // do bigger steps since the timestamps should be natural numbers only
        .with_fd_step_length(0.1)
        .solve(DVector::from_column_slice(&start_values))
    {
        Ok(solutions) => solutions,
        Err(_) => {
            return None;
        }
    };

    // a solution is only valid, if it is a root of f (i.e. f(solution) = 0)
    if !(f(solutions.clone()).iter().all(|res| *res < 0.000001)) {
        return None;
    };

    // a solution is only valid, if it actually produces a stone that hits all hailstones
    let correct_solutions: Vec<_> = hailstorm
        .iter()
        .enumerate()
        .cartesian_product(hailstorm.iter().enumerate())
        .filter(|((h1_id, _), (h2_id, _))| h1_id < h2_id)
        .map(|((h1_id, h1), (h2_id, h2))| {
            let (n1, p1, v1) = (solutions[h1_id], h1.position, h1.velocity);
            let (n2, p2, v2) = (solutions[h2_id], h2.position, h2.velocity);

            let velocity = Velocity {
                x: f64::round((n2 * v2.x + p2.x - n1 * v1.x - p1.x) / (n2 - n1)),
                y: f64::round((n2 * v2.y + p2.y - n1 * v1.y - p1.y) / (n2 - n1)),
                z: f64::round((n2 * v2.z + p2.z - n1 * v1.z - p1.z) / (n2 - n1)),
            };

            let position = Position {
                x: f64::round(n1 * v1.x + p1.x - n1 * velocity.x),
                y: f64::round(n1 * v1.y + p1.y - n1 * velocity.y),
                z: f64::round(n1 * v1.z + p1.z - n1 * velocity.z),
            };
            Hailstone { velocity, position }
        })
        .filter(|stone| hailstorm.iter().all(|h| stone.hits(&h)))
        .fold(Vec::new(), |mut acc_vec, stone| {
            if acc_vec
                .iter()
                .all(|other_stone| !stone.approx_eq(&other_stone))
            {
                acc_vec.push(stone)
            };
            acc_vec
        });

    correct_solutions.last().cloned()
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day24 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, hailstorm) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    let test_area_low = if hailstorm.len() < 10 {
        7.0
    } else {
        200000000000000.0
    };
    let test_area_high = if hailstorm.len() < 10 {
        27.0
    } else {
        400000000000000.0
    };

    let intersections_in_area: Vec<_> = hailstorm
        .iter()
        .enumerate()
        .cartesian_product(hailstorm.iter().enumerate())
        .filter(|((id_a, _), (id_b, _))| id_a < id_b)
        .map(|((_, hailstone_a), (_, hailstone_b))| (hailstone_a, hailstone_b))
        .filter_map(|(hailstone_a, hailstone_b)| {
            if let Some(res) = hailstone_a.intersect_x_y(hailstone_b) {
                Some((hailstone_a, hailstone_b, res))
            } else {
                None
            }
        })
        .filter(|(hailstone_a, hailstone_b, position)| {
            test_area_low <= position.x
                && position.x <= test_area_high
                && test_area_low <= position.y
                && position.y <= test_area_high
                && (hailstone_a.velocity.x <= 0.0 && position.x <= hailstone_a.position.x
                    || 0.0 <= hailstone_a.velocity.x && hailstone_a.position.x <= position.x)
                && (hailstone_a.velocity.y <= 0.0 && position.y <= hailstone_a.position.y
                    || 0.0 <= hailstone_a.velocity.y && hailstone_a.position.y <= position.y)
                && (hailstone_b.velocity.x <= 0.0 && position.x <= hailstone_b.position.x
                    || 0.0 <= hailstone_b.velocity.x && hailstone_b.position.x <= position.x)
                && (hailstone_b.velocity.y <= 0.0 && position.y <= hailstone_b.position.y
                    || 0.0 <= hailstone_b.velocity.y && hailstone_b.position.y <= position.y)
        })
        .collect();

    println!("Answer Part 1: {:?}", intersections_in_area.len());

    // search for the solution on all available cores in parallel
    let num_threads = thread::available_parallelism()?.get();
    let found_solution = sync::Arc::new(sync::atomic::AtomicBool::new(false));

    thread::scope(|s| {
        (0..num_threads).for_each(|_| {
            let hailstorm = hailstorm.clone();
            let found_solution = found_solution.clone();
            s.spawn(move || {
                while !found_solution.load(sync::atomic::Ordering::Relaxed) {
                    if let Some(hailstone) = try_find_stone(&hailstorm) {
                        found_solution.store(true, sync::atomic::Ordering::Relaxed);

                        let answer = (hailstone.position.x
                            + hailstone.position.y
                            + hailstone.position.z) as u128;
                        println!("Answer Part 2: {:?}", answer);
                    }
                }
            });
        })
    });

    Ok(())
}
