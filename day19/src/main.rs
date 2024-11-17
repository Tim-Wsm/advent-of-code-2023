/*
--- Day 19: Aplenty ---
The Elves of Gear Island are thankful for your help and send you on your way.
They even have a hang glider that someone stole from Desert Island; since you're
already going that direction, it would help them a lot if you would use it to
get down there and return it to them.

As you reach the bottom of the relentless avalanche of machine parts, you
discover that they're already forming a formidable heap. Don't worry, though - a
group of Elves is already here organizing the parts, and they have a system.

To start, each part is rated in each of four categories:

    x: Extremely cool looking
    m: Musical (it makes a noise when you hit it)
    a: Aerodynamic
    s: Shiny

Then, each part is sent through a series of workflows that will ultimately
accept or reject the part. Each workflow has a name and contains a list of
rules; each rule specifies a condition and where to send the part if the
condition is true. The first rule that matches the part being considered is
applied immediately, and the part moves on to the destination described by the
rule. (The last rule in each workflow has no condition and always applies if
reached.)

Consider the workflow ex{x>10:one,m<20:two,a>30:R,A}. This workflow is named ex
and contains four rules. If workflow ex were considering a specific part, it
would perform the following steps in order:

- Rule "x>10:one": If the part's x is more than 10, send the part to the
  workflow named one.
- Rule "m<20:two": Otherwise, if the part's m is less than 20, send the part to
  the workflow named two.
- Rule "a>30:R": Otherwise, if the part's a is more than 30, the part is
  immediately rejected (R).
- Rule "A": Otherwise, because no other rules matched the part, the part is
  immediately accepted (A).

If a part is sent to another workflow, it immediately switches to the start of
that workflow instead and never returns. If a part is accepted (sent to A) or
rejected (sent to R), the part immediately stops any further processing.

The system works, but it's not keeping up with the torrent of weird metal
shapes. The Elves ask if you can help sort a few parts and give you the list of
workflows and some part ratings (your puzzle input). For example:

px{a<2006:qkq,m>2090:A,rfg}
pv{a>1716:R,A}
lnx{m>1548:A,A}
rfg{s<537:gd,x>2440:R,A}
qs{s>3448:A,lnx}
qkq{x<1416:A,crn}
crn{x>2662:A,R}
in{s<1351:px,qqz}
qqz{s>2770:qs,m<1801:hdj,R}
gd{a>3333:R,R}
hdj{m>838:A,pv}

{x=787,m=2655,a=1222,s=2876}
{x=1679,m=44,a=2067,s=496}
{x=2036,m=264,a=79,s=2244}
{x=2461,m=1339,a=466,s=291}
{x=2127,m=1623,a=2188,s=1013}

The workflows are listed first, followed by a blank line, then the ratings of
the parts the Elves would like you to sort. All parts begin in the workflow
named in. In this example, the five listed parts go through the following
workflows:

    {x=787,m=2655,a=1222,s=2876}: in -> qqz -> qs -> lnx -> A
    {x=1679,m=44,a=2067,s=496}: in -> px -> rfg -> gd -> R
    {x=2036,m=264,a=79,s=2244}: in -> qqz -> hdj -> pv -> A
    {x=2461,m=1339,a=466,s=291}: in -> px -> qkq -> crn -> R
    {x=2127,m=1623,a=2188,s=1013}: in -> px -> rfg -> A

Ultimately, three parts are accepted. Adding up the x, m, a, and s rating for
each of the accepted parts gives 7540 for the part with x=787, 4623 for the part
with x=2036, and 6951 for the part with x=2127. Adding all of the ratings for
all of the accepted parts gives the sum total of 19114.

Sort through all of the parts you've been given; what do you get if you add
together all of the rating numbers for all of the parts that ultimately get
accepted?

--- Part Two ---

Even with your help, the sorting process still isn't fast enough.

One of the Elves comes up with a new plan: rather than sort parts individually
through all of these workflows, maybe you can figure out in advance which
combinations of ratings will be accepted or rejected.

Each of the four ratings (x, m, a, s) can have an integer value ranging from a
minimum of 1 to a maximum of 4000. Of all possible distinct combinations of
ratings, your job is to figure out which ones will be accepted.

In the above example, there are 167409079868000 distinct combinations of ratings
that will be accepted.

Consider only your list of workflows; the list of part ratings that the Elves
wanted you to sort is no longer relevant. How many distinct combinations of
ratings will be accepted by the Elves' workflows?
*/

use std::{env, error::Error, fs};

use std::collections::HashMap;

use nom::sequence::separated_pair;
use nom::{
    branch::alt,
    character::complete::{alpha1, anychar, char, digit1, newline},
    combinator::map,
    multi::separated_list1,
    sequence::{delimited, pair, tuple},
    IResult,
};

/*--------------------------- Model -------------------------------------------*/

#[derive(Debug, Clone)]
enum Operation {
    LessThan { op1: char, op2: usize },
    GreaterThan { op1: char, op2: usize },
    None,
}

#[derive(Debug, PartialEq, Clone)]
enum Target {
    Accepted,
    Rejected,
    Rule(String),
}

#[derive(Debug, Clone)]
struct Rule {
    operation: Operation,
    target: Target,
}

#[derive(Debug, Clone)]
struct Workflow {
    name: String,
    rules: Vec<Rule>,
}

#[derive(Debug, Clone)]
struct Part {
    values: HashMap<char, usize>,
}

#[derive(Debug, Clone)]
struct AbstractPart {
    values: HashMap<char, (usize, usize)>,
}

/*--------------------------- Parsing -----------------------------------------*/

fn parse_target(input: &str) -> IResult<&str, Target> {
    alt((
        map(char('A'), |_| Target::Accepted),
        map(char('R'), |_| Target::Rejected),
        map(alpha1, |name: &str| Target::Rule(name.to_string())),
    ))(input)
}

fn parse_rule(input: &str) -> IResult<&str, Rule> {
    alt((
        map(
            tuple((anychar, char('>'), digit1, char(':'), parse_target)),
            |(var, _, num_str, _, target)| Rule {
                operation: Operation::GreaterThan {
                    op1: var,
                    op2: num_str.parse::<usize>().unwrap(),
                },
                target,
            },
        ),
        map(
            tuple((anychar, char('<'), digit1, char(':'), parse_target)),
            |(var, _, num_str, _, target)| Rule {
                operation: Operation::LessThan {
                    op1: var,
                    op2: num_str.parse::<usize>().unwrap(),
                },
                target,
            },
        ),
        map(parse_target, |target| Rule {
            operation: Operation::None,
            target,
        }),
    ))(input)
}

fn parse_workflow(input: &str) -> IResult<&str, Workflow> {
    map(
        tuple((
            alpha1,
            delimited(char('{'), separated_list1(char(','), parse_rule), char('}')),
        )),
        |(name_str, rules)| Workflow {
            name: name_str.to_string(),
            rules,
        },
    )(input)
}

fn parse_part(input: &str) -> IResult<&str, Part> {
    map(
        delimited(
            char('{'),
            separated_list1(char(','), separated_pair(anychar, char('='), digit1)),
            char('}'),
        ),
        |val_pairs: Vec<(char, &str)>| Part {
            values: val_pairs
                .into_iter()
                .map(|(c, v)| (c, v.parse::<usize>().unwrap()))
                .collect(),
        },
    )(input)
}

fn parse_input(input: &str) -> IResult<&str, (Vec<Workflow>, Vec<Part>)> {
    separated_pair(
        separated_list1(newline, parse_workflow),
        pair(newline, newline),
        separated_list1(newline, parse_part),
    )(input)
}

/*--------------------------- Helper Functions --------------------------------*/

fn part_is_accepted(workflows: &HashMap<String, Workflow>, part: &Part) -> bool {
    let mut target = Target::Rule("in".to_string());

    loop {
        match target {
            Target::Accepted | Target::Rejected => break,
            Target::Rule(ref rule_name) => {
                let rules = &workflows[rule_name].rules;

                target = rules
                    .iter()
                    .find(|rule| match rule.operation {
                        Operation::GreaterThan { op1, op2 } => part.values[&op1] > op2,
                        Operation::LessThan { op1, op2 } => part.values[&op1] < op2,
                        Operation::None => true,
                    })
                    .map(|rule| rule.target.clone())
                    .unwrap();
            }
        }
    }

    target == Target::Accepted
}

fn apply_operation_abstract(
    operation: &Operation,
    abstract_part: &AbstractPart,
) -> (Option<AbstractPart>, Option<AbstractPart>) {
    match operation {
        Operation::None => (Some(abstract_part.clone()), None),
        Operation::LessThan { op1, op2 } => {
            let (lower, upper) = abstract_part.values[op1];

            if upper < *op2 {
                (Some(abstract_part.clone()), None)
            } else if lower >= *op2 {
                (None, Some(abstract_part.clone()))
            } else {
                let mut abstract_part_true = abstract_part.clone();
                abstract_part_true.values.insert(*op1, (lower, op2 - 1));

                let mut abstract_part_false = abstract_part.clone();
                abstract_part_false.values.insert(*op1, (*op2, upper));

                (Some(abstract_part_true), Some(abstract_part_false))
            }
        }
        Operation::GreaterThan { op1, op2 } => {
            let (lower, upper) = abstract_part.values[op1];

            if lower > *op2 {
                (Some(abstract_part.clone()), None)
            } else if upper <= *op2 {
                (None, Some(abstract_part.clone()))
            } else {
                let mut abstract_part_true = abstract_part.clone();
                abstract_part_true.values.insert(*op1, (*op2 + 1, upper));

                let mut abstract_part_false = abstract_part.clone();
                abstract_part_false.values.insert(*op1, (lower, *op2));

                (Some(abstract_part_true), Some(abstract_part_false))
            }
        }
    }
}

fn apply_rules_abstract(
    rules: &Vec<Rule>,
    pos: usize,
    abstract_part: &AbstractPart,
) -> Vec<(AbstractPart, Target)> {
    assert!(pos < rules.len());

    let (true_opt, false_opt) = apply_operation_abstract(&rules[pos].operation, abstract_part);

    true_opt
        .into_iter()
        .map(|abstract_part_true| (abstract_part_true, rules[pos].target.clone()))
        .chain(false_opt.into_iter().flat_map(|abstract_part_false| {
            apply_rules_abstract(rules, pos + 1, &abstract_part_false)
        }))
        .collect()
}

fn abstract_part_find_accepted(
    workflows: &HashMap<String, Workflow>,
    abstract_part: &AbstractPart,
    target: &Target,
) -> Vec<AbstractPart> {
    match target {
        Target::Accepted => vec![abstract_part.clone()],
        Target::Rejected => vec![],
        Target::Rule(rule_name) => {
            apply_rules_abstract(&workflows[rule_name].rules, 0, abstract_part)
                .iter()
                .flat_map(|(next_abstract_part, next_target)| {
                    abstract_part_find_accepted(&workflows, next_abstract_part, next_target)
                })
                .collect()
        }
    }
}

/*--------------------------- Main --------------------------------------------*/

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day19 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, (workflow_list, parts)) = parse_input(&content).unwrap();
    assert_eq!(rest, "\n");

    let workflows: HashMap<String, Workflow> = workflow_list
        .into_iter()
        .map(|workflow| (workflow.name.clone(), workflow))
        .collect();

    let accepted_part_sum: usize = parts
        .iter()
        .filter(|part| part_is_accepted(&workflows, part))
        .map(|part| part.values.iter().map(|(_, value)| value).sum::<usize>())
        .sum();

    println!("Answer Part 1: {:?}", accepted_part_sum);

    let abstract_part_4000 = AbstractPart {
        values: HashMap::from([
            ('x', (1, 4000)),
            ('m', (1, 4000)),
            ('a', (1, 4000)),
            ('s', (1, 4000)),
        ]),
    };

    let viable_abstract_rules = abstract_part_find_accepted(
        &workflows,
        &abstract_part_4000,
        &Target::Rule("in".to_string()),
    );

    let sum_viable_rules_4000: usize = viable_abstract_rules
        .iter()
        .map(|abstract_part| {
            abstract_part
                .values
                .iter()
                .map(|(_, (lower, upper))| (upper + 1 - lower))
                .fold(1, |x, y| x * y)
        })
        .sum();

    println!("Answer Part 2: {:?}", sum_viable_rules_4000);

    Ok(())
}
