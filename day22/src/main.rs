/*
--- Day 22: Sand Slabs ---

Enough sand has fallen; it can finally filter water for Snow Island.

Well, almost.

The sand has been falling as large compacted bricks of sand, piling up to form an impressive stack
here near the edge of Island Island. In order to make use of the sand to filter water, some of the
bricks will need to be broken apart - nay, disintegrated - back into freely flowing sand.

The stack is tall enough that you'll have to be careful about choosing which bricks to
disintegrate; if you disintegrate the wrong brick, large portions of the stack could topple, which
sounds pretty dangerous.

The Elves responsible for water filtering operations took a snapshot of the bricks while they were
still falling (your puzzle input) which should let you work out which bricks are safe to
disintegrate. For example:

1,0,1~1,2,1
0,0,2~2,0,2
0,2,3~2,2,3
0,0,4~0,2,4
2,0,5~2,2,5
0,1,6~2,1,6
1,1,8~1,1,9

Each line of text in the snapshot represents the position of a single brick at the time the
snapshot was taken. The position is given as two x,y,z coordinates - one for each end of the brick
- separated by a tilde (~). Each brick is made up of a single straight line of cubes, and the Elves
were even careful to choose a time for the snapshot that had all of the free-falling bricks at
integer positions above the ground, so the whole snapshot is aligned to a three-dimensional cube
grid.

A line like 2,2,2~2,2,2 means that both ends of the brick are at the same coordinate - in other
words, that the brick is a single cube.

Lines like 0,0,10~1,0,10 or 0,0,10~0,1,10 both represent bricks that are two cubes in volume, both
oriented horizontally. The first brick extends in the x direction, while the second brick extends
in the y direction.

A line like 0,0,1~0,0,10 represents a ten-cube brick which is oriented vertically. One end of the
brick is the cube located at 0,0,1, while the other end of the brick is located directly above it
at 0,0,10.

The ground is at z=0 and is perfectly flat; the lowest z value a brick can have is therefore 1. So,
5,5,1~5,6,1 and 0,2,1~0,2,5 are both resting on the ground, but 3,3,2~3,3,3 was above the ground at
the time of the snapshot.

Because the snapshot was taken while the bricks were still falling, some bricks will still be in
the air; you'll need to start by figuring out where they will end up. Bricks are magically
stabilized, so they never rotate, even in weird situations like where a long horizontal brick is
only supported on one end. Two bricks cannot occupy the same position, so a falling brick will come
to rest upon the first other brick it encounters.

Here is the same example again, this time with each brick given a letter so it can be marked in
diagrams:

1,0,1~1,2,1   <- A
0,0,2~2,0,2   <- B
0,2,3~2,2,3   <- C
0,0,4~0,2,4   <- D
2,0,5~2,2,5   <- E
0,1,6~2,1,6   <- F
1,1,8~1,1,9   <- G

At the time of the snapshot, from the side so the x axis goes left to right, these bricks are
arranged like this:

 x
012
.G. 9
.G. 8
... 7
FFF 6
..E 5 z
D.. 4
CCC 3
BBB 2
.A. 1
--- 0

Rotating the perspective 90 degrees so the y axis now goes left to right, the same bricks are
arranged like this:

 y
012
.G. 9
.G. 8
... 7
.F. 6
EEE 5 z
DDD 4
..C 3
B.. 2
AAA 1
--- 0

Once all of the bricks fall downward as far as they can go, the stack looks like this, where ?
means bricks are hidden behind other bricks at that location:

 x
012
.G. 6
.G. 5
FFF 4
D.E 3 z
??? 2
.A. 1
--- 0

Again from the side:

 y
012
.G. 6
.G. 5
.F. 4
??? 3 z
B.C 2
AAA 1
--- 0

Now that all of the bricks have settled, it becomes easier to tell which bricks are supporting
which other bricks:

    Brick A is the only brick supporting bricks B and C.
    Brick B is one of two bricks supporting brick D and brick E.
    Brick C is the other brick supporting brick D and brick E.
    Brick D supports brick F.
    Brick E also supports brick F.
    Brick F supports brick G.
    Brick G isn't supporting any bricks.

Your first task is to figure out which bricks are safe to disintegrate. A brick can be safely
disintegrated if, after removing it, no other bricks would fall further directly downward. Don't
actually disintegrate any bricks - just determine what would happen if, for each brick, only that
brick were disintegrated. Bricks can be disintegrated even if they're completely surrounded by
other bricks; you can squeeze between bricks if you need to.

In this example, the bricks can be disintegrated as follows:

    Brick A cannot be disintegrated safely; if it were disintegrated, bricks B and C would both fall.
    Brick B can be disintegrated; the bricks above it (D and E) would still be supported by brick C.
    Brick C can be disintegrated; the bricks above it (D and E) would still be supported by brick B.
    Brick D can be disintegrated; the brick above it (F) would still be supported by brick E.
    Brick E can be disintegrated; the brick above it (F) would still be supported by brick D.
    Brick F cannot be disintegrated; the brick above it (G) would fall.
    Brick G can be disintegrated; it does not support any other bricks.

So, in this example, 5 bricks can be safely disintegrated.

Figure how the blocks will settle based on the snapshot. Once they've settled, consider
disintegrating a single brick; how many bricks could be safely chosen as the one to get
disintegrated?
*/

use std::{env, error::Error, fs};

use std::collections::{HashSet, VecDeque};

use nom::{
    character::complete::{char, digit1, newline},
    combinator::{map, map_res},
    multi::separated_list1,
    sequence::{separated_pair, tuple},
    IResult,
};

use rayon::prelude::*;

use itertools::*;

/*--------------------------- Model -------------------------------------------*/

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Coordinate {
    x: isize,
    y: isize,
    z: isize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Brick {
    id: usize,
    start: Coordinate,
    end: Coordinate,
}

impl Brick {
    fn highest_z(&self) -> isize {
        if self.start.z > self.end.z {
            self.start.z
        } else {
            self.end.z
        }
    }

    fn lowest_z(&self) -> isize {
        if self.start.z < self.end.z {
            self.start.z
        } else {
            self.end.z
        }
    }

    // "adapted" from https://www.geeksforgeeks.org/check-if-two-given-line-segments-intersect/
    fn intersect_x_y(&self, other: &Self) -> bool {
        // Given three collinear points p, q, r, the function checks if
        // point q lies on line segment 'pr'
        let on_segment = |p: Coordinate, q: Coordinate, r: Coordinate| {
            q.x <= isize::max(p.x, r.x)
                && q.x >= isize::min(p.x, r.x)
                && q.y <= isize::max(p.y, r.y)
                && q.y >= isize::min(p.y, r.y)
        };

        // To find orientation of ordered triplet (p, q, r).
        // The function returns following values
        // 0 --> p, q and r are collinear
        // 1 --> Clockwise
        // 2 --> Counterclockwise
        let orientation = |p: Coordinate, q: Coordinate, r: Coordinate| {
            // See https://www.geeksforgeeks.org/orientation-3-ordered-points/
            // for details of below formula.
            match (q.y - p.y) * (r.x - q.x) - (q.x - p.x) * (r.y - q.y) {
                // collinear
                0 => 0,
                // clock
                val if val > 0 => 1,
                // or counterclock wise
                _ => 2,
            }
        };

        // Find the four orientations needed for general and
        // special cases
        let o1 = orientation(self.start, self.end, other.start);
        let o2 = orientation(self.start, self.end, other.end);
        let o3 = orientation(other.start, other.end, self.start);
        let o4 = orientation(other.start, other.end, self.end);

        // General case
        o1 != o2 && o3 != o4 ||
        // Special Cases
        // self.start, self.end and other.start are collinear and other.start
        // lies on segment self.startself.end
        o1 == 0 && on_segment(self.start, other.start, self.end) ||
        // self.start, self.end and other.end are collinear and other.end lies
        // on segment self.startself.end
        o2 == 0 && on_segment(self.start, other.end, self.end) ||
        // other.start, other.end and self.start are collinear and self.start
        // lies on segment other.startother.end
        o3 == 0 && on_segment(other.start, self.start, other.end) ||
        // other.start, other.end and self.end are collinear and self.end lies
        // on segment other.startother.end
        o4 == 0 && on_segment(other.start, self.end, other.end)
    }

    fn collision_z(&self, other: &Self) -> Option<isize> {
        // if other is lower than self, and if if self and other do intersect on
        // x and y axis the bricks will collide at the upper edge of other
        if other.highest_z() <= self.lowest_z() && self.intersect_x_y(other) {
            return Some(other.highest_z());
        }
        // otherwise they won't collide
        None
    }
}

/*--------------------------- Parsing -----------------------------------------*/

fn parse_coordinate(input: &str) -> IResult<&str, Coordinate> {
    map_res(
        tuple((digit1, char(','), digit1, char(','), digit1)),
        |(x_str, _, y_str, _, z_str): (&str, char, &str, char, &str)| {
            Ok::<Coordinate, std::num::ParseIntError>(Coordinate {
                x: x_str.parse::<isize>()?,
                y: y_str.parse::<isize>()?,
                z: z_str.parse::<isize>()?,
            })
        },
    )(input)
}

fn parse_input(input: &str) -> IResult<&str, Vec<Brick>> {
    separated_list1(
        newline,
        map(
            separated_pair(parse_coordinate, char('~'), parse_coordinate),
            |(start, end)| Brick { id: 0, start, end },
        ),
    )(input)
}

/*--------------------------- Printing ----------------------------------------*/

fn _print_x_y_z(bricks: &Vec<Brick>) {
    let max_x = bricks
        .iter()
        .flat_map(|brick| [brick.start.x, brick.end.x])
        .max()
        .unwrap();

    let max_y = bricks
        .iter()
        .flat_map(|brick| [brick.start.y, brick.end.y])
        .max()
        .unwrap();

    let max_z = bricks
        .iter()
        .flat_map(|brick| [brick.start.z, brick.end.z])
        .max()
        .unwrap();

    let brick_to_name = |brick: &Brick| {
        let pos = bricks.iter().position(|x| x == brick).unwrap();
        ('A' as u8 + pos as u8) as char
    };

    print!("x-z achsis\n\n");

    (0..=max_x).for_each(|x| print!("{}", x));

    print!("\n");

    (0..=max_z).rev().for_each(|z| {
        (0..=max_x).for_each(|x| {
            let names_at_x_z: Vec<_> = bricks
                .iter()
                .filter(|brick| {
                    brick.start.x <= x && x <= brick.end.x && brick.start.z <= z && z <= brick.end.z
                })
                .map(brick_to_name)
                .collect();

            match names_at_x_z.len() {
                0 => print!("."),
                1 => print!("{}", names_at_x_z[0]),
                _ => print!("?"),
            }
        });
        print!(" {}\n", z)
    });

    print!("\n\ny-z axis\n\n");
    (0..=max_z).rev().for_each(|z| {
        (0..=max_y).for_each(|y| {
            let names_at_y_z: Vec<_> = bricks
                .iter()
                .filter(|brick| {
                    brick.start.y <= y && y <= brick.end.y && brick.start.z <= z && z <= brick.end.z
                })
                .map(brick_to_name)
                .collect();

            match names_at_y_z.len() {
                0 => print!("."),
                1 => print!("{}", names_at_y_z[0]),
                _ => print!("?"),
            }
        });
        print!(" {}\n", z)
    })
}

fn _print_two_x_y(a: &Brick, b: &Brick) {
    let max_x = [a.start.x, a.end.x, b.start.x, b.end.x]
        .into_iter()
        .max()
        .unwrap();
    let max_y = [a.start.y, a.end.y, b.start.y, b.end.y]
        .into_iter()
        .max()
        .unwrap();

    (0..=max_y).rev().for_each(|y| {
        print!("{} ", y);
        (0..=max_x).for_each(|x| {
            match (
                a.start.x <= x && x <= a.end.x && a.start.y <= y && y <= a.end.y,
                b.start.x <= x && x <= b.end.x && b.start.y <= y && y <= b.end.y,
            ) {
                (true, true) => print!("x"),
                (true, false) => print!("a"),
                (false, true) => print!("b"),
                (false, false) => print!("."),
            }
        });
        print!("\n")
    });

    print!("  ");
    (0..=max_x).for_each(|x| print!("{}", x));
    print!("\n")
}

/*--------------------------- Helper Functions --------------------------------*/

fn fall_one_step(bricks: &Vec<Brick>) -> Vec<Brick> {
    bricks
        .iter()
        .map(|brick| {
            let collision_points: Vec<_> = bricks
                .iter()
                .filter(|other_brick| brick != *other_brick)
                .filter_map(|other_brick| brick.collision_z(other_brick))
                .sorted()
                .collect();

            let shift_z = if let Some(last) = collision_points.last() {
                brick.lowest_z() - (*last + 1)
            } else {
                brick.lowest_z() - 1
            };

            Brick {
                id: brick.id,
                start: Coordinate {
                    z: brick.start.z - shift_z,
                    ..brick.start
                },
                end: Coordinate {
                    z: brick.end.z - shift_z,
                    ..brick.end
                },
            }
        })
        .collect()
}

fn settle_bricks(bricks: &Vec<Brick>) -> Vec<Brick> {
    let mut settled_bricks = bricks.clone();

    let mut next_step = fall_one_step(&settled_bricks);

    // TODO: this could be significantly faster by only moving the bricks at the bottom
    while settled_bricks != next_step {
        settled_bricks = next_step;
        next_step = fall_one_step(&settled_bricks);
    }

    settled_bricks
}

fn balancing_on(brick: &Brick, bricks: &Vec<Brick>) -> HashSet<Brick> {
    bricks
        .iter()
        .filter(|other_brick| {
            *other_brick != brick
                && brick.highest_z() + 1 == other_brick.lowest_z()
                && brick.intersect_x_y(other_brick)
        })
        .map(|brick| brick.clone())
        .collect()
}

fn can_be_removed(brick: &Brick, bricks: &Vec<Brick>) -> bool {
    balancing_on(brick, bricks).iter().all(|balancing_brick| {
        bricks.iter().any(|other_brick| {
            other_brick != brick && balancing_on(other_brick, bricks).contains(balancing_brick)
        })
    })
}

fn balancing_on_rec(start: &Brick, bricks: &Vec<Brick>) -> HashSet<Brick> {
    let mut next = VecDeque::from([*start]);
    let mut fallen = HashSet::new();

    while let Some(brick) = next.pop_front() {
        let new_fallen: HashSet<_> = balancing_on(&brick, &bricks)
            .into_iter()
            .filter(|balancing_brick| !fallen.contains(balancing_brick))
            .filter(|balancing_brick| {
                bricks.iter().all(|other_brick| {
                    brick == *other_brick
                        || fallen.contains(other_brick)
                        || !balancing_on(other_brick, &bricks).contains(&balancing_brick)
                })
            })
            .collect();

        fallen = fallen
            .into_iter()
            .chain(new_fallen.clone().into_iter())
            .collect();

        next.append(&mut new_fallen.into_iter().collect::<VecDeque<_>>());
    }

    fallen
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day22 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, bricks) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    // assert that there are no "diagonale bricks"
    assert!(bricks.iter().all(|brick| {
        brick.start.x == brick.end.x && brick.start.y == brick.end.y
            || brick.start.x == brick.end.x && brick.start.z == brick.end.z
            || brick.start.y == brick.end.y && brick.start.z == brick.end.z
    }));

    // add unique ids to every block
    let bricks = bricks
        .into_iter()
        .enumerate()
        .map(|(id, brick)| Brick { id, ..brick })
        .collect();

    let settled_bricks: Vec<_> = settle_bricks(&bricks)
        .into_iter()
        .sorted_by_key(|brick| brick.lowest_z())
        .rev()
        .collect();

    let bricks_that_could_be_removed: Vec<_> = settled_bricks
        .iter()
        .filter(|brick| can_be_removed(brick, &settled_bricks))
        .map(|brick| brick.clone())
        .collect();

    println!("Answer Part 1: {:?}", bricks_that_could_be_removed.len());

    let sum_bricks_falling: usize = settled_bricks
        .par_iter()
        .filter(|brick| !can_be_removed(brick, &settled_bricks))
        .map(|brick| balancing_on_rec(brick, &settled_bricks).len())
        .sum();

    println!("Answer Part 2: {:?}", sum_bricks_falling);

    Ok(())
}
