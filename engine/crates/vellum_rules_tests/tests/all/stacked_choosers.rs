//! Tokens that share a slot and each act for themselves: one gathers the +1/+1 counters of all
//! creatures, and each of two chooses the creature its combat damage goes to, with test-only
//! cards.
//!
//! Implements: none. Exercises CR 122.5 and CR 510.1.

use vellum_card::prelude::*;

use super::stacks::{
    activate_and_resolve, large_game_of, put_token_stack_on_battlefield, refresh_and_decide,
};
use crate::facade::card::Purpose;
use crate::facade::state::CounterKind;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Replay, Scratch, apply};

static GATHERER: CardDef =
    card(
        "Test Gatherer",
        &[Face::EMPTY
            .cost(ManaCost::NONE)
            .types(Types::CREATURE)
            .power_toughness(1, 1)
            .abilities(&[Ability::activated(Cost::mana(ManaCost::NONE)).effect(
                &Effect::Keyword(&KeywordEffect::MoveAllCountersOfKind {
                    from: Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                    },
                    to: Objects::This,
                    kind: CounterKind::PlusOne,
                }),
            )])],
    );

static GIANT: CardDef = card(
    "Test Giant",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .keywords(Keywords::HASTE)
        .abilities(&[Ability::rule_change(&assigns_combat_damage(
            Objects::This,
            Assigns::ToOneDefendingCreature,
        ))])],
);

static WALL: CardDef = card(
    "Test Wall",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(0, 9)
        .keywords(Keywords::DEFENDER)],
);

static CARDS: CardTable = CardTable::new(&[&GATHERER, &GIANT, &WALL]);
const DECK: &Decklist = &[(58, "Test Wall"), (1, "Test Gatherer"), (1, "Test Giant")];

#[test]
fn one_token_of_a_stack_gathers_every_counter_and_none_is_made() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let stack = put_token_stack_on_battlefield(&t, &mut s, me, &GATHERER, 3);
    s.board()
        .set_counters(stack, CounterKind::PlusOne, 2)
        .unwrap();
    activate_and_resolve(&t, &mut s, 0);
    let mut each: Vec<(u64, u64)> = (s.battlefield().iter())
        .map(|&slot| {
            let counters = s.counters_of(slot, CounterKind::PlusOne);
            (u64::from(counters), s.multiplicity(slot))
        })
        .collect();
    each.sort_unstable();
    assert_eq!(each, [(0, 2), (6, 1)]);
}

#[test]
fn each_token_of_an_attacking_stack_chooses_its_own_creature() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let them = s.next_player(me);
    let giants = put_token_stack_on_battlefield(&t, &mut s, me, &GIANT, 2);
    // Two walls alike, so that they are one answer until one of them is chosen.
    let walls = [(); 2].map(|()| put_token_stack_on_battlefield(&t, &mut s, them, &WALL, 1));
    let mut x = Scratch::new();
    let mut asked = 0;
    let mut first = None;
    for _ in 0..100 {
        let d = refresh_and_decide(&t, &mut s);
        let options = || (0..d.len()).filter_map(|i| d.candidates.option(Choice::at(i)));
        let at = if d.prompt.purpose == Purpose::AssignToDefender {
            asked += 1;
            // The first Giant takes whichever stands for both, and the second the other one.
            let taken = (asked == 2).then(|| first.expect("a wall chosen"));
            let at = options().position(|opt| {
                matches!(opt, Opt::Object(slot) if walls.contains(&slot) && Some(slot) != taken)
            });
            if let Some(Opt::Object(slot)) = at.and_then(|at| options().nth(at)) {
                first.get_or_insert(slot);
            }
            at
        } else if d.kind == DecisionKind::Attacker {
            options().position(|opt| opt == Opt::attack(giants))
        } else {
            options().position(|opt| matches!(opt, Opt::Pass | Opt::Done))
        };
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(at.unwrap_or(0)));
        if asked == 2 && d.kind == DecisionKind::Priority {
            break;
        }
    }
    assert_eq!(walls.map(|wall| s.object(wall).damage()), [4, 4]);
}
