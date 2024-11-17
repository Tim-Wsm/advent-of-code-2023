/*
--- Day 25: Snowverload ---

Still somehow without snow, you go to the last place you haven't checked: the
center of Snow Island, directly below the waterfall.

Here, someone has clearly been trying to fix the problem. Scattered everywhere
are hundreds of weather machines, almanacs, communication modules, hoof prints,
machine parts, mirrors, lenses, and so on.

Somehow, everything has been wired together into a massive snow-producing
apparatus, but nothing seems to be running. You check a tiny screen on one of
the communication modules: Error 2023. It doesn't say what Error 2023 means, but
it does have the phone number for a support line printed on it.

"Hi, you've reached Weather Machines And So On, Inc. How can I help you?" You
explain the situation.

"Error 2023, you say? Why, that's a power overload error, of course! It means
you have too many components plugged in. Try unplugging some components and--"
You explain that there are hundreds of components here and you're in a bit of a
hurry.

"Well, let's see how bad it is; do you see a big red reset button somewhere? It
should be on its own module. If you push it, it probably won't fix anything, but
it'll report how overloaded things are." After a minute or two, you find the
reset button; it's so big that it takes two hands just to get enough leverage to
push it. Its screen then displays:

SYSTEM OVERLOAD!

Connected components would require
power equal to at least 100 stars!

"Wait, how many components did you say are plugged in? With that much equipment,
you could produce snow for an entire--" You disconnect the call.

You have nowhere near that many stars - you need to find a way to disconnect at
least half of the equipment here, but it's already Christmas! You only have time
to disconnect three wires.

Fortunately, someone left a wiring diagram (your puzzle input) that shows how
the components are connected. For example:

jqt: rhn xhk nvd
rsh: frs pzl lsr
xhk: hfx
cmg: qnr nvd lhk bvb
rhn: xhk bvb hfx
bvb: xhk hfx
pzl: lsr hfx nvd
qnr: nvd
ntq: jqt hfx bvb xhk
nvd: lhk
lsr: lhk
rzs: qnr cmg lsr rsh
frs: qnr lhk lsr

Each line shows the name of a component, a colon, and then a list of other
components to which that component is connected. Connections aren't directional;
abc: xyz and xyz: abc both represent the same configuration. Each connection
between two components is represented only once, so some components might only
ever appear on the left or right side of a colon.

In this example, if you disconnect the wire between hfx/pzl, the wire between
bvb/cmg, and the wire between nvd/jqt, you will divide the components into two
separate, disconnected groups:

    9 components: cmg, frs, lhk, lsr, nvd, pzl, qnr, rsh, and rzs.
    6 components: bvb, hfx, jqt, ntq, rhn, and xhk.

Multiplying the sizes of these groups together produces 54.

Find the three wires you need to disconnect in order to divide the components
into two separate groups. What do you get if you multiply the sizes of these two
groups together?
*/

use std::{env, error::Error, fs};

use std::collections::{HashMap, HashSet};

use nom::{
    bytes::complete::tag,
    character::complete::{alpha1, newline, space1},
    combinator::map,
    multi::separated_list1,
    sequence::separated_pair,
    IResult,
};

use rayon::prelude::*;

use itertools::Itertools;

/*--------------------------- Model -------------------------------------------*/

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Component {
    name: String,
}

/*--------------------------- Parsing -----------------------------------------*/

fn component(input: &str) -> IResult<&str, Component> {
    map(alpha1, |name_str: &str| Component {
        name: name_str.to_string(),
    })(input)
}

fn parse_input(input: &str) -> IResult<&str, HashSet<(Component, Component)>> {
    map(
        separated_list1(
            newline,
            separated_pair(component, tag(": "), separated_list1(space1, component)),
        ),
        |input: Vec<(Component, Vec<Component>)>| {
            input
                .into_iter()
                .flat_map(|(component, connections)| {
                    connections
                        .into_iter()
                        .map(move |connected| (component.clone(), connected.clone()))
                })
                .collect()
        },
    )(input)
}

/*--------------------------- Helper Functions --------------------------------*/

fn find_groups(connections: &HashSet<(Component, Component)>) -> Vec<HashSet<Component>> {
    let components: HashSet<Component> = connections
        .iter()
        .flat_map(|(a, b)| vec![a.clone(), b.clone()])
        .collect();

    // construct the list of groups component wise
    components
        .into_iter()
        .fold(Vec::new(), |acc_groups, component| {
            // split groups into groups that contain a connection to the new component,
            // and groups that do not contain this connection
            let (groups_with_connection, mut other_groups): (Vec<_>, Vec<_>) =
                acc_groups.into_iter().partition(|group| {
                    group.iter().any(|other_component| {
                        connections.contains(&(component.clone(), other_component.clone()))
                            || connections.contains(&(other_component.clone(), component.clone()))
                    })
                });

            // merge the groups that are connected to the new component, and add
            // the new component into that group
            let merged_groups_with_component = groups_with_connection
                .into_iter()
                .flat_map(|group| group.into_iter())
                .chain([component].into_iter())
                .collect();

            // add the new group back to the remaing groups
            other_groups.push(merged_groups_with_component);
            other_groups
        })
}

fn calc_distances(
    connections: &HashSet<(Component, Component)>,
) -> HashMap<Component, HashMap<Component, usize>> {
    // the set of all components of the graph
    let components: HashSet<Component> = connections
        .iter()
        .flat_map(|(a, b)| vec![a.clone(), b.clone()])
        .collect();

    // a mapping from components to all connected components
    let component_to_connections: HashMap<Component, HashSet<Component>> = components
        .iter()
        .map(|component| {
            let connections_for_component = components
                .clone()
                .into_iter()
                .filter(|other_component| {
                    connections.contains(&(component.clone(), other_component.clone()))
                        || connections.contains(&(other_component.clone(), component.clone()))
                })
                .collect();

            (component.clone(), connections_for_component)
        })
        .collect();

    // Helper function for merging two maps of distances.
    // Returns (map_acc, false), iff map_acc == map for indicating fixpoint.
    let merge_distances = |(map_acc, updated_acc): (HashMap<Component, usize>, bool),
                           map: HashMap<Component, usize>| {
        map.into_iter().fold(
            (map_acc, updated_acc),
            |(mut distances_acc, updated_acc), (component, distance)| {
                if distances_acc.contains_key(&component) && distance < distances_acc[&component]
                    || !distances_acc.contains_key(&component)
                {
                    distances_acc.insert(component, distance);
                    (distances_acc, true)
                } else {
                    (distances_acc, updated_acc)
                }
            },
        )
    };

    let mut distances_map: HashMap<Component, HashMap<Component, usize>> = components
        .iter()
        .map(|component| (component.clone(), HashMap::from([(component.clone(), 0)])))
        .collect();

    let mut not_at_fixpoint = true;

    // find the distances by propergating distances along connections, until a
    // fixpoint is reached
    while not_at_fixpoint {
        (distances_map, not_at_fixpoint) = distances_map
            .clone()
            .into_par_iter()
            .map(|(component, old_distances)| {
                let (merged_distances, updated) = component_to_connections[&component]
                    .iter()
                    .map(|connected_component| {
                        distances_map[connected_component]
                            .clone()
                            .into_iter()
                            .map(|(other_component, distance)| (other_component, distance + 1))
                            .collect::<HashMap<_, _>>()
                    })
                    .fold((old_distances, false), merge_distances);

                (HashMap::from([(component, merged_distances)]), updated)
            })
            .reduce(
                || (HashMap::new(), false),
                |(map_1, updated_1), (map_2, updated_2)| {
                    let merged_map = map_1.into_iter().chain(map_2.into_iter()).collect();
                    (merged_map, updated_1 || updated_2)
                },
            );
    }

    distances_map
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day25 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, connections) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    let distances = calc_distances(&connections);

    // find solution for the small example via brute force
    if connections.len() < 35 {
        let answer_1: Vec<_> = connections
            .iter()
            .enumerate()
            .cartesian_product(
                connections
                    .iter()
                    .enumerate()
                    .cartesian_product(connections.iter().enumerate()),
            )
            .filter(|((id1, _), ((id2, _), (id3, _)))| id1 < id2 && id2 < id3)
            .map(|((_, connection1), ((_, connection2), (_, connection3)))| {
                let mut reduced_connections = connections.clone();
                reduced_connections.remove(connection1);
                reduced_connections.remove(connection2);
                reduced_connections.remove(connection3);

                find_groups(&reduced_connections)
            })
            .filter(|groups| groups.len() == 2)
            .map(|groups| groups.iter().map(|group| group.len()).fold(1, |x, y| x * y))
            .collect();

        println!("Answer Part 1: {:?} (via brute force)", answer_1);
        return Ok(());
    }

    // We assume that the three wires that have the "shortest longest paths" are
    // the ones that connect the two sub graphs. Reason being is that, all other longest
    // paths have to cross through these connections and thus have to be longer.
    //
    // For whatever reason this assumption does not hold for the sample input.
    //
    let removed_connections: HashSet<(Component, Component)> = connections
        .clone()
        .into_iter()
        .sorted_by_cached_key(|(component_a, component_b)| {
            distances[component_a]
                .iter()
                .chain(distances[component_b].iter())
                .map(|(_, distance)| *distance)
                .max()
                .unwrap()
        })
        .take(3)
        .collect();

    let reduced_connections: HashSet<(Component, Component)> = connections
        .clone()
        .into_iter()
        .filter(|connection| !removed_connections.contains(connection))
        .collect();

    let groups = find_groups(&reduced_connections);
    let answer_1: usize = groups.iter().map(|group| group.len()).product();

    println!("Answer Part 1: {:?}", answer_1);

    Ok(())
}
