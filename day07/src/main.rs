/*
--- Day 7: Camel Cards ---

Your all-expenses-paid trip turns out to be a one-way, five-minute ride in an
airship. (At least it's a cool airship!) It drops you off at the edge of a vast
desert and descends back to Island Island.

"Did you bring the parts?"

You turn around to see an Elf completely covered in white clothing, wearing
goggles, and riding a large camel.

"Did you bring the parts?" she asks again, louder this time. You aren't sure
what parts she's looking for; you're here to figure out why the sand stopped.

"The parts! For the sand, yes! Come with me; I will show you." She beckons you
onto the camel.

After riding a bit across the sands of Desert Island, you can see what look like
very large rocks covering half of the horizon. The Elf explains that the rocks
are all along the part of Desert Island that is directly above Island Island,
making it hard to even get there. Normally, they use big machines to move the
rocks and filter the sand, but the machines have broken down because Desert
Island recently stopped receiving the parts they need to fix the machines.

You've already assumed it'll be your job to figure out why the parts stopped
when she asks if you can help. You agree automatically.

Because the journey will take a few days, she offers to teach you the game of
Camel Cards. Camel Cards is sort of similar to poker except it's designed to be
easier to play while riding a camel.

In Camel Cards, you get a list of hands, and your goal is to order them based on
the strength of each hand. A hand consists of five cards labeled one of A, K, Q,
J, T, 9, 8, 7, 6, 5, 4, 3, or 2. The relative strength of each card follows this
order, where A is the highest and 2 is the lowest.

Every hand is exactly one type. From strongest to weakest, they are:

- Five of a kind, where all five cards have the same label: AAAAA
- Four of a kind, where four cards have the same label and one card has a
  different label: AA8AA
- Full house, where three cards have the same label, and the remaining two cards
  share a different label: 23332
- Three of a kind, where three cards have the same label, and the remaining two
  cards are each different from any other card in the hand: TTT98
- Two pair, where two cards share one label, two other cards share a second
  label, and the remaining card has a third label: 23432
- One pair, where two cards share one label, and the other three cards have a
  different label from the pair and each other: A23A4
- High card, where all cards' labels are distinct: 23456

Hands are primarily ordered based on type; for example, every full house is
stronger than any three of a kind.

If two hands have the same type, a second ordering rule takes effect. Start by
comparing the first card in each hand. If these cards are different, the hand
with the stronger first card is considered stronger. If the first card in each
hand have the same label, however, then move on to considering the second card
in each hand. If they differ, the hand with the higher second card wins;
otherwise, continue with the third card in each hand, then the fourth, then the
fifth.

So, 33332 and 2AAAA are both four of a kind hands, but 33332 is stronger because
its first card is stronger. Similarly, 77888 and 77788 are both a full house,
but 77888 is stronger because its third card is stronger (and both hands have
the same first and second card).

To play Camel Cards, you are given a list of hands and their corresponding bid
(your puzzle input). For example:

32T3K 765
T55J5 684
KK677 28
KTJJT 220
QQQJA 483

This example shows five hands; each hand is followed by its bid amount. Each
hand wins an amount equal to its bid multiplied by its rank, where the weakest
hand gets rank 1, the second-weakest hand gets rank 2, and so on up to the
strongest hand. Because there are five hands in this example, the strongest hand
will have rank 5 and its bid will be multiplied by 5.

So, the first step is to put the hands in order of strength:

- 32T3K is the only one pair and the other hands are all a stronger type, so it
  gets rank 1.
- KK677 and KTJJT are both two pair. Their first cards both have the same label,
  but the second card of KK677 is stronger (K vs T), so KTJJT gets rank 2 and
  KK677 gets rank 3.
- T55J5 and QQQJA are both three of a kind. QQQJA has a stronger first card, so
  it gets rank 5 and T55J5 gets rank 4.

Now, you can determine the total winnings of this set of hands by adding up the
result of multiplying each hand's bid with its rank (765 * 1 + 220 * 2 + 28 * 3
+ 684 * 4 + 483 * 5). So the total winnings in this example are 6440.

Find the rank of every hand in your set. What are the total winnings?

--- Part Two ---

To make things a little more interesting, the Elf introduces one additional
rule. Now, J cards are jokers - wildcards that can act like whatever card would
make the hand the strongest type possible.

To balance this, J cards are now the weakest individual cards, weaker even than
2. The other cards stay in the same order: A, K, Q, T, 9, 8, 7, 6, 5, 4, 3, 2,
J.

J cards can pretend to be whatever card is best for the purpose of determining
hand type; for example, QJJQ2 is now considered four of a kind. However, for the
purpose of breaking ties between two hands of the same type, J is always treated
as J, not the card it's pretending to be: JKKK2 is weaker than QQQQ2 because J
is weaker than Q.

Now, the above example goes very differently:

32T3K 765
T55J5 684
KK677 28
KTJJT 220
QQQJA 483

- 32T3K is still the only one pair; it doesn't contain any jokers, so its
  strength doesn't increase.
- KK677 is now the only two pair, making it the second-weakest hand.
- T55J5, KTJJT, and QQQJA are now all four of a kind! T55J5 gets rank 3, QQQJA
  gets rank 4, and KTJJT gets rank 5.

With the new joker rule, the total winnings in this example are 5905.

Using the new joker rule, find the rank of every hand in your set. What are the
new total winnings?
*/

use std::{cmp, env, error::Error, fs};

use nom::{
    character::complete::{alphanumeric1, digit1, newline, space1},
    combinator::map,
    multi::separated_list1,
    sequence::separated_pair,
    IResult,
};

use itertools::Itertools;

use strum::IntoEnumIterator;
use strum_macros::EnumIter;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, EnumIter)]
enum Card {
    A = 14,
    K = 13,
    Q = 12,
    J = 11,
    Ten = 10,
    Nine = 9,
    Eight = 8,
    Seven = 7,
    Six = 6,
    Five = 5,
    Four = 4,
    Three = 3,
    Two = 2,
}

impl Card {
    fn from(c: char) -> Self {
        match c {
            'A' => Self::A,
            'K' => Self::K,
            'Q' => Self::Q,
            'J' => Self::J,
            'T' => Self::Ten,
            '9' => Self::Nine,
            '8' => Self::Eight,
            '7' => Self::Seven,
            '6' => Self::Six,
            '5' => Self::Five,
            '4' => Self::Four,
            '3' => Self::Three,
            '2' => Self::Two,
            any => panic!("Card::from can not convert {}", any),
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum HandType {
    FiveOfAKind = 6,
    FourOfAKind = 5,
    FullHouse = 4,
    ThreeOfAKind = 3,
    TwoPair = 2,
    Pair = 1,
    HighCard = 0,
}

impl HandType {
    fn from_cards(cards: &Vec<Card>) -> Self {
        let has_at_least = |card: Card, count: usize| {
            cards
                .iter()
                .filter(|other_card| card == **other_card)
                .collect::<Vec<_>>()
                .len()
                == count
        };

        if Card::iter().any(|card| has_at_least(card, 5)) {
            return Self::FiveOfAKind;
        }
        if Card::iter().any(|card| has_at_least(card, 4)) {
            return Self::FourOfAKind;
        }

        let triple_opt = Card::iter().find(|card| has_at_least(*card, 3));
        if let Some(triple_card) = triple_opt {
            if Card::iter().any(|card| card != triple_card && has_at_least(card, 2)) {
                return Self::FullHouse;
            } else {
                return Self::ThreeOfAKind;
            }
        }
        if Card::iter()
            .filter(|card| has_at_least(*card, 2))
            .collect::<Vec<_>>()
            .len()
            == 2
        {
            return Self::TwoPair;
        }
        if Card::iter().any(|card| has_at_least(card, 2)) {
            return Self::Pair;
        }

        return Self::HighCard;
    }
}

#[derive(Debug, PartialEq, Eq, Ord)]
struct Hand {
    cards: Vec<Card>,
    hand_type: HandType,
    bid: usize,
}

impl PartialOrd for Hand {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        match self.hand_type.cmp(&other.hand_type) {
            cmp::Ordering::Equal => {
                let non_equal_cards = self
                    .cards
                    .iter()
                    .zip(&other.cards)
                    .map(|(card, other_card)| card.cmp(&other_card))
                    .filter(|ord| *ord != cmp::Ordering::Equal)
                    .collect::<Vec<_>>();
                if !non_equal_cards.is_empty() {
                    Some(non_equal_cards[0])
                } else {
                    Some(cmp::Ordering::Equal)
                }
            }
            leq_or_geq => Some(leq_or_geq),
        }
    }
}

fn parse_hands(input: &str) -> IResult<&str, Vec<Hand>> {
    separated_list1(
        newline,
        map(
            separated_pair(
                map(alphanumeric1, |s: &str| {
                    s.chars().map(Card::from).collect::<Vec<Card>>()
                }),
                space1,
                digit1,
            ),
            |(cards, bid_str): (Vec<Card>, &str)| {
                let bid: usize = bid_str.parse().unwrap();
                let hand_type = HandType::from_cards(&cards);
                Hand {
                    cards,
                    hand_type,
                    bid,
                }
            },
        ),
    )(input)
}

/*******************************
 * CODE FOR PART 2
 *
 * The code only differs in how the card J is treated.
 *******************************/

#[derive(Debug, Clone, Copy, EnumIter, PartialEq, Eq, PartialOrd, Ord)]
enum CardWithJoker {
    A = 14,
    K = 13,
    Q = 12,
    Ten = 10,
    Nine = 9,
    Eight = 8,
    Seven = 7,
    Six = 6,
    Five = 5,
    Four = 4,
    Three = 3,
    Two = 2,
    J = 1,
}

impl CardWithJoker {
    fn from(c: char) -> Self {
        match c {
            'A' => Self::A,
            'K' => Self::K,
            'Q' => Self::Q,
            'T' => Self::Ten,
            '9' => Self::Nine,
            '8' => Self::Eight,
            '7' => Self::Seven,
            '6' => Self::Six,
            '5' => Self::Five,
            '4' => Self::Four,
            '3' => Self::Three,
            '2' => Self::Two,
            'J' => Self::J,
            any => panic!("CardWithJoker::from can not convert {}", any),
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum HandWithJokerType {
    FiveOfAKind = 6,
    FourOfAKind = 5,
    FullHouse = 4,
    ThreeOfAKind = 3,
    TwoPair = 2,
    Pair = 1,
    HighCardWithJoker = 0,
}

impl HandWithJokerType {
    fn from_cards(cards: &Vec<CardWithJoker>) -> Self {
        let has_at_least = |card: CardWithJoker, count: usize| {
            cards
                .iter()
                .filter(|other_card| card == **other_card)
                .collect::<Vec<_>>()
                .len()
                == count
        };

        if CardWithJoker::iter().any(|card| has_at_least(card, 5)) {
            return Self::FiveOfAKind;
        }
        if CardWithJoker::iter().any(|card| has_at_least(card, 4)) {
            return Self::FourOfAKind;
        }

        let triple_opt = CardWithJoker::iter().find(|card| has_at_least(*card, 3));
        if let Some(triple_card) = triple_opt {
            if CardWithJoker::iter().any(|card| card != triple_card && has_at_least(card, 2)) {
                return Self::FullHouse;
            } else {
                return Self::ThreeOfAKind;
            }
        }
        if CardWithJoker::iter()
            .filter(|card| has_at_least(*card, 2))
            .collect::<Vec<_>>()
            .len()
            == 2
        {
            return Self::TwoPair;
        }
        if CardWithJoker::iter().any(|card| has_at_least(card, 2)) {
            return Self::Pair;
        }

        return Self::HighCardWithJoker;
    }

    fn from_cards_with_joker(cards: &Vec<CardWithJoker>) -> Self {
        let permutations = CardWithJoker::iter()
            .filter(|card| *card != CardWithJoker::J)
            .map(|card| {
                cards
                    .clone()
                    .into_iter()
                    .map(|other_card| match other_card {
                        CardWithJoker::J => card,
                        _ => other_card,
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        permutations.iter().map(|cards| Self::from_cards(cards)).sorted().rev().next().unwrap()
    }
}

#[derive(Debug, PartialEq, Eq, Ord)]
struct HandWithJoker {
    cards: Vec<CardWithJoker>,
    hand_type: HandWithJokerType,
    bid: usize,
}

impl PartialOrd for HandWithJoker {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        match self.hand_type.cmp(&other.hand_type) {
            cmp::Ordering::Equal => {
                let non_equal_cards = self
                    .cards
                    .iter()
                    .zip(&other.cards)
                    .map(|(card, other_card)| card.cmp(&other_card))
                    .filter(|ord| *ord != cmp::Ordering::Equal)
                    .collect::<Vec<_>>();
                if !non_equal_cards.is_empty() {
                    Some(non_equal_cards[0])
                } else {
                    Some(cmp::Ordering::Equal)
                }
            }
            leq_or_geq => Some(leq_or_geq),
        }
    }
}

fn parse_hands_with_joker(input: &str) -> IResult<&str, Vec<HandWithJoker>> {
    separated_list1(
        newline,
        map(
            separated_pair(
                map(alphanumeric1, |s: &str| {
                    s.chars()
                        .map(CardWithJoker::from)
                        .collect::<Vec<CardWithJoker>>()
                }),
                space1,
                digit1,
            ),
            |(cards, bid_str): (Vec<CardWithJoker>, &str)| {
                let bid: usize = bid_str.parse().unwrap();
                let hand_type = HandWithJokerType::from_cards_with_joker(&cards);
                HandWithJoker {
                    cards,
                    hand_type,
                    bid,
                }
            },
        ),
    )(input)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "usage: ./day06 FILE");

    let content = fs::read_to_string(&args[1])?;

    let (rest, hands) = parse_hands(&content).unwrap();
    assert_eq!(rest, "\n");

    let sorted_hands = hands.iter().sorted().collect::<Vec<_>>();

    let scores = sorted_hands
        .iter()
        .zip(1..=sorted_hands.len())
        .map(|(hand, rank)| hand.bid * rank)
        .collect::<Vec<_>>();

    println!("Answer Part 1: {:?}", scores.iter().sum::<usize>());

    let (rest, hands_with_joker) = parse_hands_with_joker(&content).unwrap();
    assert_eq!(rest, "\n");

    let sorted_hands_with_joker = hands_with_joker.iter().sorted().collect::<Vec<_>>();

    let scores_with_joker = sorted_hands_with_joker
        .iter()
        .zip(1..=sorted_hands.len())
        .map(|(hand, rank)| hand.bid * rank)
        .collect::<Vec<_>>();

    println!(
        "Answer Part 2: {:?}",
        scores_with_joker.iter().sum::<usize>()
    );

    Ok(())
}
