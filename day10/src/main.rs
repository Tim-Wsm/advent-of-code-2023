/*
--- Day 10: Pipe Maze ---

You use the hang glider to ride the hot air from Desert Island all the way up to
the floating metal island. This island is surprisingly cold and there definitely
aren't any thermals to glide on, so you leave your hang glider behind.

You wander around for a while, but you don't find any people or animals.
However, you do occasionally find signposts labeled "Hot Springs" pointing in a
seemingly consistent direction; maybe you can find someone at the hot springs
and ask them where the desert-machine parts are made.

The landscape here is alien; even the flowers and trees are made of metal. As
you stop to admire some metal grass, you notice something metallic scurry away
in your peripheral vision and jump into a big pipe! It didn't look like any
animal you've ever seen; if you want a better look, you'll need to get ahead of
it.

Scanning the area, you discover that the entire field you're standing on is
densely packed with pipes; it was hard to tell at first because they're the same
metallic silver color as the "ground". You make a quick sketch of all of the
surface pipes you can see (your puzzle input).

The pipes are arranged in a two-dimensional grid of tiles:

- | is a vertical pipe connecting north and south.
- - is a horizontal pipe connecting east and west.
- L is a 90-degree bend connecting north and east.
- J is a 90-degree bend connecting north and west.
- 7 is a 90-degree bend connecting south and west.
- F is a 90-degree bend connecting south and east.
- . is ground; there is no pipe in this tile.
- S is the starting position of the animal; there is a pipe on this tile, but
  your sketch doesn't show what shape the pipe has.

Based on the acoustics of the animal's scurrying, you're confident the pipe that
contains the animal is one large, continuous loop.

For example, here is a square loop of pipe:

.....
.F-7.
.|.|.
.L-J.
.....

If the animal had entered this loop in the northwest corner, the sketch would
instead look like this:

.....
.S-7.
.|.|.
.L-J.
.....

In the above diagram, the S tile is still a 90-degree F bend: you can tell
because of how the adjacent pipes connect to it.

Unfortunately, there are also many pipes that aren't connected to the loop! This
sketch shows the same loop as above:

-L|F7
7S-7|
L|7||
-L-J|
L|-JF

In the above diagram, you can still figure out which pipes form the main loop:
they're the ones connected to S, pipes those pipes connect to, pipes those pipes
connect to, and so on. Every pipe in the main loop connects to its two neighbors
(including S, which will have exactly two pipes connecting to it, and which is
assumed to connect back to those two pipes).

Here is a sketch that contains a slightly more complex main loop:

..F7.
.FJ|.
SJ.L7
|F--J
LJ...

Here's the same example sketch with the extra, non-main-loop pipe tiles also
shown:

7-F7-
.FJ|7
SJLL7
|F--J
LJ.LJ

If you want to get out ahead of the animal, you should find the tile in the loop
that is farthest from the starting position. Because the animal is in the pipe,
it doesn't make sense to measure this by direct distance. Instead, you need to
find the tile that would take the longest number of steps along the loop to
reach from the starting point - regardless of which way around the loop the
animal went.

In the first example with the square loop:

.....
.S-7.
.|.|.
.L-J.
.....

You can count the distance each tile in the loop is from the starting point like
this:

.....
.012.
.1.3.
.234.
.....

In this example, the farthest point from the start is 4 steps away.

Here's the more complex loop again:

..F7.
.FJ|.
SJ.L7
|F--J
LJ...

Here are the distances for each tile on that loop:

..45.
.236.
01.78
14567
23...

Find the single giant loop starting at S. How many steps along the loop does it
take to get from the starting position to the point farthest from the starting
position?

--- Part Two ---

You quickly reach the farthest point of the loop, but the animal never emerges.
Maybe its nest is within the area enclosed by the loop?

To determine whether it's even worth taking the time to search for such a nest,
you should calculate how many tiles are contained within the loop. For example:

...........
.S-------7.
.|F-----7|.
.||.....||.
.||.....||.
.|L-7.F-J|.
.|..|.|..|.
.L--J.L--J.
...........

The above loop encloses merely four tiles - the two pairs of . in the southwest
and southeast (marked I below). The middle . tiles (marked O below) are not in
the loop. Here is the same loop again with those regions marked:

...........
.S-------7.
.|F-----7|.
.||OOOOO||.
.||OOOOO||.
.|L-7OF-J|.
.|II|O|II|.
.L--JOL--J.
.....O.....

In fact, there doesn't even need to be a full tile path to the outside for tiles
to count as outside the loop - squeezing between pipes is also allowed! Here, I
is still within the loop and O is still outside the loop:

..........
.S------7.
.|F----7|.
.||OOOO||.
.||OOOO||.
.|L-7F-J|.
.|II||II|.
.L--JL--J.
..........

In both of the above examples, 4 tiles are enclosed by the loop.

Here's a larger example:

.F----7F7F7F7F-7....
.|F--7||||||||FJ....
.||.FJ||||||||L7....
FJL7L7LJLJ||LJ.L-7..
L--J.L7...LJS7F-7L7.
....F-J..F7FJ|L7L7L7
....L7.F7||L7|.L7L7|
.....|FJLJ|FJ|F7|.LJ
....FJL-7.||.||||...
....L---J.LJ.LJLJ...

The above sketch has many random bits of ground, some of which are in the loop
(I) and some of which are outside it (O):

OF----7F7F7F7F-7OOOO
O|F--7||||||||FJOOOO
O||OFJ||||||||L7OOOO
FJL7L7LJLJ||LJIL-7OO
L--JOL7IIILJS7F-7L7O
OOOOF-JIIF7FJ|L7L7L7
OOOOL7IF7||L7|IL7L7|
OOOOO|FJLJ|FJ|F7|OLJ
OOOOFJL-7O||O||||OOO
OOOOL---JOLJOLJLJOOO

In this larger example, 8 tiles are enclosed by the loop.

Any tile that isn't part of the main loop can count as being enclosed by the
loop. Here's another example with many bits of junk pipe lying around that
aren't connected to the main loop at all:

FF7FSF7F7F7F7F7F---7
L|LJ||||||||||||F--J
FL-7LJLJ||||||LJL-77
F--JF--7||LJLJ7F7FJ-
L---JF-JLJ.||-FJLJJ7
|F|F-JF---7F7-L7L|7|
|FFJF7L7F-JF7|JL---7
7-L-JL7||F7|L7F-7F7|
L.L7LFJ|||||FJL7||LJ
L7JLJL-JLJLJL--JLJ.L

Here are just the tiles that are enclosed by the loop marked with I:

FF7FSF7F7F7F7F7F---7
L|LJ||||||||||||F--J
FL-7LJLJ||||||LJL-77
F--JF--7||LJLJIF7FJ-
L---JF-JLJIIIIFJLJJ7
|F|F-JF---7IIIL7L|7|
|FFJF7L7F-JF7IIL---7
7-L-JL7||F7|L7F-7F7|
L.L7LFJ|||||FJL7||LJ
L7JLJL-JLJLJL--JLJ.L

In this last example, 10 tiles are enclosed by the loop.

Figure out whether you have time to search for the nest by calculating the area
within the loop. How many tiles are enclosed by the loop?
*/

use std::{cmp, env, error::Error, fmt, fs};

use nom::{
    branch::alt,
    character::complete::{char, newline},
    combinator::map,
    multi::{many1, separated_list1},
    IResult,
};

/*--------------------------- Tile definitions --------------------------------*/

#[derive(Clone, PartialEq, Eq)]
enum TileKind {
    Start,
    Ground,
    VerticalPipe,
    HorizontalPipe,
    BendNorthEast,
    BendNorthWest,
    BendSouthWest,
    BendSouthEast,
}

#[derive(Clone, Debug, Eq)]
struct Tile {
    kind: TileKind,
    distance: Option<u32>,
    inside_north_east: bool,
    inside_north_west: bool,
    inside_south_east: bool,
    inside_south_west: bool,
}

impl Tile {
    fn new(kind: TileKind) -> Self {
        let distance = match kind {
            TileKind::Start => Some(0),
            _ => None,
        };
        Self {
            kind,
            distance,
            inside_north_east: true,
            inside_north_west: true,
            inside_south_east: true,
            inside_south_west: true,
        }
    }
}

/*--------------------------- Ordering / Sorting ------------------------------*/

impl cmp::PartialEq for Tile {
    fn eq(&self, other: &Self) -> bool {
        match (self.distance, other.distance) {
            (Some(distance_x), Some(distance_y)) if distance_x == distance_y => true,
            (None, None) => true,
            _ => false,
        }
    }
}

impl cmp::PartialOrd for Tile {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        match (self.distance, other.distance) {
            (Some(distance_x), Some(distance_y)) => distance_x.partial_cmp(&distance_y),
            (Some(_), None) => Some(cmp::Ordering::Greater),
            (None, Some(_)) => Some(cmp::Ordering::Less),
            (None, None) => Some(cmp::Ordering::Equal),
        }
    }
}

impl cmp::Ord for Tile {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        match (self.distance, other.distance) {
            (Some(distance_x), Some(distance_y)) => distance_x.cmp(&distance_y),
            (None, Some(_)) => cmp::Ordering::Less,
            (Some(_), None) => cmp::Ordering::Greater,
            (None, None) => cmp::Ordering::Equal,
        }
    }
}

fn parse_input(input: &str) -> IResult<&str, Vec<Vec<Tile>>> {
    separated_list1(
        newline,
        many1(alt((
            map(char('S'), |_| Tile::new(TileKind::Start)),
            map(char('.'), |_| Tile::new(TileKind::Ground)),
            map(char('|'), |_| Tile::new(TileKind::VerticalPipe)),
            map(char('-'), |_| Tile::new(TileKind::HorizontalPipe)),
            map(char('L'), |_| Tile::new(TileKind::BendNorthEast)),
            map(char('J'), |_| Tile::new(TileKind::BendNorthWest)),
            map(char('7'), |_| Tile::new(TileKind::BendSouthWest)),
            map(char('F'), |_| Tile::new(TileKind::BendSouthEast)),
        ))),
    )(input)
}

/*--------------------------- Printing ----------------------------------------*/

impl fmt::Debug for TileKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TileKind::Start => write!(f, "  S  "),
            TileKind::Ground => write!(f, "     "),
            TileKind::VerticalPipe => write!(f, "  ┃  "),
            TileKind::HorizontalPipe => write!(f, "━━━━━"),
            TileKind::BendNorthEast => write!(f, "  ┗━━"),
            TileKind::BendNorthWest => write!(f, "━━┛  "),
            TileKind::BendSouthWest => write!(f, "━━┓  "),
            TileKind::BendSouthEast => write!(f, "  ┏━━"),
        }
    }
}

fn print_distances(grid: &Vec<Vec<Tile>>) {
    grid.iter().for_each(|line| {
        line.iter().for_each(|tile| {
            if let Some(distance) = tile.distance {
                if format!("{}", distance).len() == 1 {
                    print! {"{}    ", distance}
                }
                if format!("{}", distance).len() == 2 {
                    print! {"{}   ", distance}
                }
                if format!("{}", distance).len() == 3 {
                    print! {"{}  ", distance}
                }
                if format!("{}", distance).len() == 4 {
                    print! {"{} ", distance}
                }
                assert!(format!("{}", distance).len() <= 4);
            } else {
                print!("{:?}", tile.kind)
            }
        });
        print!("\n")
    })
}

fn print_inside_outside(grid: &Vec<Vec<Tile>>) {
    grid.iter().for_each(|line| {
        line.iter().for_each(|tile| {
            if tile.inside_north_west {
                print!("I")
            } else {
                print!("O")
            }
            print!("   ");
            if tile.inside_north_east {
                print!("I")
            } else {
                print!("O")
            }
        });
        print!("\n");
        line.iter().for_each(|tile| {
            if tile.kind == TileKind::Ground {
                if tile.inside_north_west {
                    print!("I");
                } else {
                    print!("O");
                }
            }
            print!("{:?}", tile.kind)
        });
        print!("\n");
        line.iter().for_each(|tile| {
            if tile.inside_south_west {
                print!("I")
            } else {
                print!("O")
            }
            print!("   ");
            if tile.inside_south_east {
                print!("I")
            } else {
                print!("O")
            }
        });
        print!("\n");
    })
}

/*--------------------------- Iteration Functions -----------------------------*/

fn matrix_apply_kernel<T, F>(matrix: &Vec<Vec<T>>, kernel: &F) -> (Vec<Vec<T>>, bool)
where
    T: std::fmt::Debug + Clone,
    F: Fn(&T, Option<&T>, Option<&T>, Option<&T>, Option<&T>) -> Option<T>,
{
    (0..(matrix.len() as i32)).fold((Vec::new(), false), |(mut new_matrix, updated), i| {
        let (new_row, row_updated) = (0..(matrix[0].len() as i32)).fold(
            (Vec::new(), false),
            move |(mut new_row, updated), j| {
                let north = if 0 <= (i - 1) {
                    Some(&matrix[(i - 1) as usize][j as usize])
                } else {
                    None
                };
                let east = if ((j + 1) as usize) < matrix[0].len() {
                    Some(&matrix[(i) as usize][(j + 1) as usize])
                } else {
                    None
                };
                let south = if ((i + 1) as usize) < matrix.len() {
                    Some(&matrix[(i + 1) as usize][(j) as usize])
                } else {
                    None
                };
                let west = if 0 <= (j - 1) {
                    Some(&matrix[(i) as usize][(j - 1) as usize])
                } else {
                    None
                };

                if let Some(new_node) =
                    kernel(&matrix[i as usize][j as usize], north, east, south, west)
                {
                    new_row.push(new_node);
                    (new_row, true)
                } else {
                    new_row.push(matrix[i as usize][j as usize].clone());
                    (new_row, updated)
                }
            },
        );
        new_matrix.push(new_row);
        (new_matrix, row_updated || updated)
    })
}

/*--------------------------- Calculate Distances -----------------------------*/

fn distance_north(north: Option<&Tile>) -> Vec<u32> {
    if let Some(north_node) = north {
        match (&north_node.kind, north_node.distance) {
            (
                TileKind::Start
                | TileKind::VerticalPipe
                | TileKind::BendSouthWest
                | TileKind::BendSouthEast,
                Some(distance),
            ) => vec![distance + 1],
            _ => vec![],
        }
    } else {
        vec![]
    }
}

fn distance_south(south: Option<&Tile>) -> Vec<u32> {
    if let Some(south_node) = south {
        match (&south_node.kind, south_node.distance) {
            (
                TileKind::Start
                | TileKind::VerticalPipe
                | TileKind::BendNorthWest
                | TileKind::BendNorthEast,
                Some(distance),
            ) => vec![distance + 1],
            _ => vec![],
        }
    } else {
        vec![]
    }
}

fn distance_east(east: Option<&Tile>) -> Vec<u32> {
    if let Some(east_node) = east {
        match (&east_node.kind, east_node.distance) {
            (
                TileKind::Start
                | TileKind::HorizontalPipe
                | TileKind::BendSouthWest
                | TileKind::BendNorthWest,
                Some(distance),
            ) => vec![distance + 1],
            _ => vec![],
        }
    } else {
        vec![]
    }
}

fn distance_west(west: Option<&Tile>) -> Vec<u32> {
    if let Some(west_node) = west {
        match (&west_node.kind, west_node.distance) {
            (
                TileKind::Start
                | TileKind::HorizontalPipe
                | TileKind::BendSouthEast
                | TileKind::BendNorthEast,
                Some(distance),
            ) => vec![distance + 1],
            _ => vec![],
        }
    } else {
        vec![]
    }
}

fn compute_distance_step(
    node: &Tile,
    north: Option<&Tile>,
    east: Option<&Tile>,
    south: Option<&Tile>,
    west: Option<&Tile>,
) -> Option<Tile> {
    // We already know the distance -> do nothing
    if node.distance != None {
        return None;
    }

    // compute new distance from neighbor
    let neighbours = match &node.kind {
        TileKind::VerticalPipe => {
            vec![distance_north(north), distance_south(south)]
        }
        TileKind::HorizontalPipe => {
            vec![distance_east(east), distance_west(west)]
        }
        TileKind::BendNorthEast => {
            vec![distance_north(north), distance_east(east)]
        }
        TileKind::BendNorthWest => {
            vec![distance_north(north), distance_west(west)]
        }
        TileKind::BendSouthEast => {
            vec![distance_south(south), distance_east(east)]
        }
        TileKind::BendSouthWest => {
            vec![distance_south(south), distance_west(west)]
        }
        _ => vec![],
    };
    let distance = neighbours.into_iter().flatten().min();

    // return new node, if value has changed
    if distance != node.distance {
        Some(Tile {
            distance,
            ..(node.clone())
        })
    } else {
        None
    }
}

/*--------------------------- Calculate Inside Nodes --------------------------*/

fn compute_inside(
    node: &Tile,
    north: Option<&Tile>,
    east: Option<&Tile>,
    south: Option<&Tile>,
    west: Option<&Tile>,
) -> Option<Tile> {
    // propergate "outsideness" from neighbouring nodes
    let new_inside_north_east = if let (Some(north_node), Some(east_node)) = (north, east) {
        node.inside_north_east && north_node.inside_south_east && east_node.inside_north_west
    } else {
        false
    };

    let new_inside_south_east = if let (Some(east_node), Some(south_node)) = (east, south) {
        node.inside_south_east && east_node.inside_south_west && south_node.inside_north_east
    } else {
        false
    };

    let new_inside_south_west = if let (Some(south_node), Some(west_node)) = (south, west) {
        node.inside_south_west && south_node.inside_north_west && west_node.inside_south_east
    } else {
        false
    };

    let new_inside_north_west = if let (Some(west_node), Some(north_node)) = (west, north) {
        node.inside_north_west && west_node.inside_north_east && north_node.inside_south_west
    } else {
        false
    };

    // propergate "outsideness" inside the node
    // if node is not part of the labyrinth, pass through it
    let (inside_north_west, inside_north_east, inside_south_east, inside_south_west) =
        match node.kind {
            TileKind::Start => (
                new_inside_north_west,
                new_inside_north_east,
                new_inside_south_east,
                new_inside_south_west,
            ),
            TileKind::VerticalPipe if node.distance != None => {
                let new_inside_east = new_inside_north_east && new_inside_south_east;
                let new_inside_west = new_inside_north_west && new_inside_south_west;
                (
                    new_inside_west,
                    new_inside_east,
                    new_inside_east,
                    new_inside_west,
                )
            }
            TileKind::HorizontalPipe if node.distance != None => {
                let new_inside_north = new_inside_north_east && new_inside_north_west;
                let new_inside_south = new_inside_south_east && new_inside_south_west;
                (
                    new_inside_north,
                    new_inside_north,
                    new_inside_south,
                    new_inside_south,
                )
            }
            TileKind::BendNorthWest if node.distance != None => {
                let new_inside_long_edge =
                    new_inside_north_east && new_inside_south_east && new_inside_south_west;
                (
                    new_inside_north_west,
                    new_inside_long_edge,
                    new_inside_long_edge,
                    new_inside_long_edge,
                )
            }
            TileKind::BendNorthEast if node.distance != None => {
                let new_inside_long_edge =
                    new_inside_south_east && new_inside_south_west && new_inside_north_west;
                (
                    new_inside_long_edge,
                    new_inside_north_east,
                    new_inside_long_edge,
                    new_inside_long_edge,
                )
            }
            TileKind::BendSouthEast if node.distance != None => {
                let new_inside_long_edge =
                    new_inside_south_west && new_inside_north_west && new_inside_north_east;
                (
                    new_inside_long_edge,
                    new_inside_long_edge,
                    new_inside_south_east,
                    new_inside_long_edge,
                )
            }
            TileKind::BendSouthWest if node.distance != None => {
                let new_inside_long_edge =
                    new_inside_north_east && new_inside_north_east && new_inside_south_east;
                (
                    new_inside_long_edge,
                    new_inside_long_edge,
                    new_inside_long_edge,
                    new_inside_south_west,
                )
            }
            _ =>
            /*case for ground of for line that is not part of the labyrinth*/
            {
                let new_inside = new_inside_north_east
                    && new_inside_south_east
                    && new_inside_south_west
                    && new_inside_north_west;
                (new_inside, new_inside, new_inside, new_inside)
            }
        };

    if node.inside_north_west != inside_north_west
        || node.inside_north_east != inside_north_east
        || node.inside_south_east != inside_south_east
        || node.inside_south_west != inside_south_west
    {
        Some(Tile {
            inside_north_west,
            inside_north_east,
            inside_south_east,
            inside_south_west,
            ..node.clone()
        })
    } else {
        None
    }
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day10 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, mut grid) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    print_distances(&grid);

    // compute the distances to the start node
    let mut no_fixpoint = true;
    while no_fixpoint {
        (grid, no_fixpoint) = matrix_apply_kernel(&grid, &compute_distance_step);
    }

    // find the node with the highest distance to the start point
    let max_distance = grid.clone().into_iter().flatten().max();

    println!("------------------------------");

    print_distances(&grid);

    // mark all nodes connecting to the outside border, which are not separated
    // by the labyrinth as not inside (i.e. as outside).
    no_fixpoint = true;
    while no_fixpoint {
        (grid, no_fixpoint) = matrix_apply_kernel(&grid, &compute_inside);
    }

    // count the number of nodes that are inside the labyrinth
    let num_inside = grid
        .iter()
        .flatten()
        .filter(|node| {
            node.distance == None
                && node.inside_north_east
                && node.inside_north_west
                && node.inside_south_east
                && node.inside_south_west
        })
        .count();

    println!("\n------------------------------");

    print_inside_outside(&grid);

    println!("\n------------------------------");

    println!(
        "Answer Part 1: {:?}",
        max_distance.unwrap().distance.unwrap()
    );
    println!("Answer Part 2: {:?}", num_inside);

    Ok(())
}
