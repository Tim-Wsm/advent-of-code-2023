/*
--- Day 20: Pulse Propagation ---

With your help, the Elves manage to find the right parts and fix all of the
machines. Now, they just need to send the command to boot up the machines and
get the sand flowing again.

The machines are far apart and wired together with long cables. The cables don't
connect to the machines directly, but rather to communication modules attached
to the machines that perform various initialization tasks and also act as
communication relays.

Modules communicate using pulses. Each pulse is either a high pulse or a low
pulse. When a module sends a pulse, it sends that type of pulse to each module
in its list of destination modules.

There are several different types of modules:

Flip-flop modules (prefix %) are either on or off; they are initially off. If a
flip-flop module receives a high pulse, it is ignored and nothing happens.
However, if a flip-flop module receives a low pulse, it flips between on and
off. If it was off, it turns on and sends a high pulse. If it was on, it turns
off and sends a low pulse.

Conjunction modules (prefix &) remember the type of the most recent pulse
received from each of their connected input modules; they initially default to
remembering a low pulse for each input. When a pulse is received, the
conjunction module first updates its memory for that input. Then, if it
remembers high pulses for all inputs, it sends a low pulse; otherwise, it sends
a high pulse.

There is a single broadcast module (named broadcaster). When it receives a
pulse, it sends the same pulse to all of its destination modules.

Here at Desert Machine Headquarters, there is a module with a single button on
it called, aptly, the button module. When you push the button, a single low
pulse is sent directly to the broadcaster module.

After pushing the button, you must wait until all pulses have been delivered and
fully handled before pushing it again. Never push the button if modules are
still processing pulses.

Pulses are always processed in the order they are sent. So, if a pulse is sent
to modules a, b, and c, and then module a processes its pulse and sends more
pulses, the pulses sent to modules b and c would have to be handled first.

The module configuration (your puzzle input) lists each module. The name of the
module is preceded by a symbol identifying its type, if any. The name is then
followed by an arrow and a list of its destination modules. For example:

broadcaster -> a, b, c
%a -> b
%b -> c
%c -> inv
&inv -> a

In this module configuration, the broadcaster has three destination modules
named a, b, and c. Each of these modules is a flip-flop module (as indicated by
the % prefix). a outputs to b which outputs to c which outputs to another module
named inv. inv is a conjunction module (as indicated by the & prefix) which,
because it has only one input, acts like an inverter (it sends the opposite of
the pulse type it receives); it outputs to a.

By pushing the button once, the following pulses are sent:

button -low-> broadcaster
broadcaster -low-> a
broadcaster -low-> b
broadcaster -low-> c
a -high-> b
b -high-> c
c -high-> inv
inv -low-> a
a -low-> b
b -low-> c
c -low-> inv
inv -high-> a

After this sequence, the flip-flop modules all end up off, so pushing the button again repeats the same sequence.

Here's a more interesting example:

broadcaster -> a
%a -> inv, con
&inv -> b
%b -> con
&con -> output

This module configuration includes the broadcaster, two flip-flops (named a and
b), a single-input conjunction module (inv), a multi-input conjunction module
(con), and an untyped module named output (for testing purposes). The
multi-input conjunction module con watches the two flip-flop modules and, if
they're both on, sends a low pulse to the output module.

Here's what happens if you push the button once:

button -low-> broadcaster
broadcaster -low-> a
a -high-> inv
a -high-> con
inv -low-> b
con -high-> output
b -high-> con
con -low-> output

Both flip-flops turn on and a low pulse is sent to output! However, now that
both flip-flops are on and con remembers a high pulse from each of its two
inputs, pushing the button a second time does something different:

button -low-> broadcaster
broadcaster -low-> a
a -low-> inv
a -low-> con
inv -high-> b
con -high-> output

Flip-flop a turns off! Now, con remembers a low pulse from module a, and so it
sends only a high pulse to output.

Push the button a third time:

button -low-> broadcaster
broadcaster -low-> a
a -high-> inv
a -high-> con
inv -low-> b
con -low-> output
b -low-> con
con -high-> output

This time, flip-flop a turns on, then flip-flop b turns off. However, before b
can turn off, the pulse sent to con is handled first, so it briefly remembers
all high pulses for its inputs and sends a low pulse to output. After that,
flip-flop b turns off, which causes con to update its state and send a high
pulse to output.

Finally, with a on and b off, push the button a fourth time:

button -low-> broadcaster
broadcaster -low-> a
a -low-> inv
a -low-> con
inv -high-> b
con -high-> output

This completes the cycle: a turns off, causing con to remember only low pulses
and restoring all modules to their original states.

To get the cables warmed up, the Elves have pushed the button 1000 times. How
many pulses got sent as a result (including the pulses sent by the button
itself)?

In the first example, the same thing happens every time the button is pushed: 8
low pulses and 4 high pulses are sent. So, after pushing the button 1000 times,
8000 low pulses and 4000 high pulses are sent. Multiplying these together gives
32000000.

In the second example, after pushing the button 1000 times, 4250 low pulses and
2750 high pulses are sent. Multiplying these together gives 11687500.

Consult your module configuration; determine the number of low pulses and high
pulses that would be sent after pushing the button 1000 times, waiting for all
pulses to be fully handled after each push of the button. What do you get if you
multiply the total number of low pulses sent by the total number of high pulses
sent?

*/

use std::{env, error::Error, fs};

use std::collections::{HashMap, HashSet, VecDeque};

use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha0, alpha1, char, newline},
    combinator::map,
    multi::separated_list1,
    sequence::tuple,
    IResult,
};

use rayon::prelude::*;

/*--------------------------- Model -------------------------------------------*/

#[derive(Debug, Clone, PartialEq)]
enum ModuleType {
    Broadcaster,
    FlipFlop { state: bool },
    Conjunction,
    Receiver,
}

#[derive(Debug, Clone, PartialEq)]
struct Module {
    module_type: ModuleType,
    name: String,
    inputs: HashMap<String, bool>,
    outputs: HashSet<String>,
}

/*--------------------------- Parsing -----------------------------------------*/

fn parse_type(input: &str) -> IResult<&str, ModuleType> {
    alt((
        map(char('%'), |_| ModuleType::FlipFlop { state: false }),
        map(char('&'), |_| ModuleType::Conjunction),
        map(tag("broadcaster"), |_| ModuleType::Broadcaster),
    ))(input)
}

fn parse_outputs(input: &str) -> IResult<&str, HashSet<String>> {
    map(separated_list1(tag(", "), alpha1), |outputs_vec| {
        outputs_vec
            .into_iter()
            .map(|s: &str| s.to_string())
            .collect()
    })(input)
}

fn parse_input(input: &str) -> IResult<&str, Vec<Module>> {
    separated_list1(
        newline,
        map(
            tuple((parse_type, alpha0, tag(" -> "), parse_outputs)),
            |(module_type, name_str, _, outputs): (ModuleType, &str, &str, HashSet<String>)| {
                Module {
                    module_type,
                    name: name_str.to_string(),
                    outputs,
                    inputs: HashMap::new(),
                }
            },
        ),
    )(input)
}

/*--------------------------- Printing ----------------------------------------*/

/*--------------------------- Helper Functions --------------------------------*/

fn propergate_signal(
    modules: &HashMap<String, Module>,
) -> (HashMap<String, Module>, Vec<(String, bool)>) {
    // give up signal to broadcaster (has name "")
    let mut signal_queue: VecDeque<(String, String, bool)> =
        VecDeque::from([("".to_string(), "".to_string(), false)]);

    let mut pulses: Vec<_> = vec![("".to_string(), false)];

    let mut state = modules.clone();

    while let Some((module_src_name, module_dst_name, signal)) = signal_queue.pop_front() {
        if let Some(mut module_dst) = state.remove(&module_dst_name) {
            // When a pulse is received, the conjunction module first updates
            // its memory for that input.
            module_dst.inputs.insert(module_src_name.clone(), signal);

            let out_signal_opt = match module_dst.module_type {
                ModuleType::Broadcaster => Some(signal),
                ModuleType::FlipFlop { state } if !signal => {
                    // If it was off, it turns on and sends a high pulse. If it was
                    // on, it turns off and sends a low pulse.
                    Some(!state)
                }
                ModuleType::Conjunction => {
                    // Then, if it remembers high pulses for all inputs, it sends a low
                    // pulse; otherwise, it sends a high pulse.
                    Some(!module_dst.inputs.iter().all(|(_, state)| *state))
                }
                _ => None,
            };

            pulses.extend(module_dst.outputs.iter().filter_map(|_| {
                out_signal_opt.map(|out_signal| (module_dst_name.clone(), out_signal))
            }));

            signal_queue.extend(module_dst.outputs.iter().filter_map(|output_name| {
                out_signal_opt
                    .map(|out_signal| (module_dst_name.clone(), output_name.clone(), out_signal))
            }));

            module_dst.module_type = match module_dst.module_type {
                ModuleType::FlipFlop { state } if !signal => {
                    // If it was off, it turns on and sends a high pulse. If it was
                    // on, it turns off and sends a low pulse.
                    ModuleType::FlipFlop { state: !state }
                }
                _ => module_dst.module_type,
            };

            state.insert(module_dst_name.clone(), module_dst);
        }
    }

    (state, pulses)
}

fn backwards_reachable(
    modules: &HashMap<String, Module>,
    node: String,
    steps: usize,
) -> HashSet<String> {
    let mut reachable: HashSet<String> = HashSet::from([node]);

    for _ in 0..steps {
        reachable = reachable
            .clone()
            .into_iter()
            .flat_map(|node_name| {
                modules[&node_name]
                    .inputs
                    .iter()
                    .map(|(name, _)| name.clone())
            })
            .collect();
    }

    reachable
}

fn split_into_subgraphs(
    modules: &HashMap<String, Module>,
    split_nodes: &HashSet<String>,
) -> Vec<HashMap<String, Module>> {
    let mut subgraphs: Vec<HashMap<String, Module>> = modules
        .clone()
        .into_iter()
        .filter(|(module_name, _)| !split_nodes.contains(module_name))
        .map(|(module_name, module)| HashMap::from([(module_name, module)]))
        .collect();

    // graphs are connected if they appear as inputs or outputs of other nodes
    // EXEPT for nodes at which the graph should be split
    let graphs_connected = |graph: &HashMap<String, Module>,
                            other_graph: &HashMap<String, Module>| {
        graph.iter().any(|(module_name, module)| {
            other_graph.iter().any(|(other_module_name, other_module)| {
                if split_nodes.contains(module_name) || split_nodes.contains(other_module_name) {
                    return false;
                }
                module.outputs.iter().any(|name| name == other_module_name)
                    || other_module.outputs.iter().any(|name| name == module_name)
            })
        })
    };

    // merge all subgraphs that are connected until a fixpoint is reached
    let mut fixpoint = vec![];
    while fixpoint != subgraphs {
        fixpoint = subgraphs.clone();

        subgraphs = subgraphs
            .clone()
            .iter()
            .map(|graph| {
                subgraphs
                    .iter()
                    .filter(|other_graph| graphs_connected(graph, other_graph))
                    .map(|x| x.clone())
                    .fold(graph.clone(), |map_acc, map| {
                        map_acc.into_iter().chain(map.into_iter()).collect()
                    })
            })
            .fold(Vec::new(), |mut subgraphs_acc, subgraph| {
                if subgraphs_acc
                    .iter()
                    .all(|other_subgraph| subgraph != *other_subgraph)
                {
                    subgraphs_acc.push(subgraph);
                }
                subgraphs_acc
            });
    }

    // add split nodes to each subgraph
    subgraphs
        .into_iter()
        .map(|graph| {
            split_nodes
                .clone()
                .into_iter()
                .filter(|name| modules.contains_key(name))
                .fold(graph, |mut graph_acc, module_name| {
                    let module = modules[&module_name].clone();
                    graph_acc.insert(module_name, module);
                    graph_acc
                })
        })
        .collect()
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day20 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, modules_vec) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    // find all inputs for conjunction modules and store modules as hashmap
    let modules: HashMap<String, Module> = modules_vec
        .iter()
        .chain(
            vec![Module {
                name: "rx".to_string(),
                module_type: ModuleType::Receiver,
                outputs: HashSet::new(),
                inputs: HashMap::new(),
            }]
            .iter(),
        )
        .map(|module| {
            let inputs: HashMap<String, bool> = modules_vec
                .iter()
                .filter(|other_module| {
                    other_module
                        .outputs
                        .iter()
                        .any(|target_name| module.name == *target_name)
                })
                .map(|other_module| (other_module.name.clone(), false))
                .collect();
            (
                module.name.clone(),
                Module {
                    inputs,
                    ..(module.clone())
                },
            )
        })
        .collect();

    // capture the signals of pressing the button 1000 times
    const ITERATIONS: usize = 1000;
    let mut modules_warmup = modules.clone();
    let mut signals = vec![vec![]];
    for _ in 0..ITERATIONS {
        let new_signals;
        (modules_warmup, new_signals) = propergate_signal(&modules_warmup);
        signals.push(new_signals);
    }

    // calculate the checksum
    let num_high_pulses = signals
        .iter()
        .flatten()
        .filter(|(_, signal)| *signal)
        .count();
    let num_low_pulses = signals
        .iter()
        .flatten()
        .filter(|(_, signal)| !signal)
        .count();
    let checksum_signals = num_high_pulses * num_low_pulses;

    println!("Answer Part 1: {:?}", checksum_signals);

    // ATTENTION: This solution only works for the specific given graph.
    // Split the graph at the node before rx, and remove the subgraph that
    // contains rx.
    let mut split_nodes = backwards_reachable(&modules, "rx".to_string(), 1);
    split_nodes.insert("".to_string());

    let subgraphs: Vec<_> = split_into_subgraphs(&modules, &split_nodes)
        .into_iter()
        .filter(|subgraph| !subgraph.contains_key("rx"))
        .collect();

    // We now want to find out in which iterations the nodes 2 steps away from
    // rx (i.e. the nodes directly next to the node at which we have split the graph).
    let targeted_nodes = backwards_reachable(&modules, "rx".to_string(), 2);

    // find the number of repetitions for which subgraph repeats
    let fixpoint_per_subgraph: Vec<_> = subgraphs
        .par_iter()
        .map(|graph| {
            let mut states = vec![];
            let mut pulses_per_rep: Vec<Vec<_>> = vec![];

            let (mut state, mut new_pulses) = propergate_signal(&graph.clone());

            while !states.iter().any(|other_state| state == *other_state) {
                states.push(state.clone());
                pulses_per_rep.push(new_pulses);
                (state, new_pulses) = propergate_signal(&state.clone());
            }

            // make sure that the "loop" starts again in the same state (and not
            // at some intermediate state)
            assert!(states[0] == state);

            // make sure that there is exactly one high signal in the "loop"
            assert!(
                pulses_per_rep
                    .iter()
                    .flatten()
                    .filter(|(src_name, val)| targeted_nodes.contains(src_name) && *val)
                    .count()
                    == 1
            );

            // Make sure that the high signal happens on the last iteration of
            // the "loop". Thus a high output will happen every states.len()
            // iterations.
            assert!(
                pulses_per_rep.iter().position(|pulses| pulses
                    .iter()
                    .any(|(src_name, val)| targeted_nodes.contains(src_name) && *val))
                    == Some(pulses_per_rep.len() - 1)
            );

            states.len()
        })
        .collect();

    // Calculate the first iteration in which all subgraphs produce a high
    // output to the "split" node. The smallest iteration that is divisible by
    // all repeating loop lengths, is the product of said repeating loop
    // lengths;
    let answer_2: usize = fixpoint_per_subgraph
        .iter()
        .map(|loop_length| loop_length)
        .product();

    println!("Answer Part 2: {:?}", answer_2);

    Ok(())
}
