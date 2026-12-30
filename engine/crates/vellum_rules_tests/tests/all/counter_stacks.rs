//! Counters put on or removed from permanents when one place holds a stack of identical tokens.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    add_counters, create_tokens, may_pay_cost, sequence, that_card, you,
};
use vellum_card::{
    Ability, CardDef, Cost, CostPart, CounterKind, Face, Filter, ManaCost, Players, Subject,
    Trigger, TriggerEvent, Types,
};

use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Replay, Scratch, apply};

use super::LAND;
use super::stacks::{
    WHITE_TOKEN_SOURCE, cast_the_spell, large_game_of, put_token_stack_on_battlefield,
    refresh_and_decide,
};

/// "You may remove three quest counters from among permanents you control."
static REMOVER: CardDef = CardDef {
    name: "Test Quest Remover",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&sequence(&[may_pay_cost(
                Players::You,
                Cost::of_parts(&[CostPart::remove_counters_among(
                    CounterKind::Quest,
                    3,
                    Filter::Any,
                )]),
            )])),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &WHITE_TOKEN_SOURCE, &REMOVER]);

const DECK: &Decklist = &[
    (48, "Test Land"),
    (4, "Test White Token Source"),
    (4, "Test Quest Remover"),
];

/// Three tokens in one place hold two counters each. Paying three takes one counter from each of
/// three picks, never one from every token of the stack.
#[test]
fn counters_are_removed_from_one_token_of_a_stack_at_a_time() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, me, &REMOVER, 1);
    let tokens = put_token_stack_on_battlefield(&t, &mut s, me, &WHITE_TOKEN_SOURCE, 3);
    s.board()
        .set_counters(tokens, CounterKind::Quest, 2)
        .unwrap();
    let d = refresh_and_decide(&t, &mut s);
    let activate = (0..d.len())
        .find(|&i| {
            matches!(
                d.candidates.option(Choice(i as u16)),
                Some(crate::facade::Opt::Activate { .. })
            )
        })
        .expect("the artifact's ability");
    let mut x = Scratch::new();
    apply(&mut s, &t, &mut x, &mut Replay, Choice(activate as u16));
    loop {
        let d = refresh_and_decide(&t, &mut s);
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        // Pass at priority, say yes to paying, and take the first token offered.
        let at = (0..d.len())
            .find(|&i| {
                matches!(
                    d.candidates.option(Choice(i as u16)),
                    Some(crate::facade::Opt::Pass | crate::facade::Opt::Yes)
                )
            })
            .unwrap_or(0);
        apply(&mut s, &t, &mut x, &mut Replay, Choice(at as u16));
    }
    let left: u64 = (s.battlefield().iter())
        .map(|&slot| s.counters_of(slot, CounterKind::Quest) * s.multiplicity(slot))
        .sum();
    assert_eq!(left, 3);
}

/// "Whenever another creature you control enters, put a +1/+1 counter on that creature."
static GREETER: CardDef = CardDef {
    name: "Test Greeter",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities: &[Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::Enters,
                    Subject::Another(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                )
            },
        )
        .effect(&add_counters(that_card(), CounterKind::PlusOne, 1))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Create three 2/2 creature tokens."
static MUSTER: CardDef = CardDef {
    name: "Test Muster",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&create_tokens(you(), &WHITE_TOKEN_SOURCE, 3))],
        ..Face::EMPTY
    }],
    tokens: &[&WHITE_TOKEN_SOURCE],
};

static MUSTER_CARDS: CardTable = CardTable::new(&[&LAND, &WHITE_TOKEN_SOURCE, &GREETER, &MUSTER]);

const MUSTER_DECK: &Decklist = &[
    (48, "Test Land"),
    (4, "Test Greeter"),
    (4, "Test Muster"),
];

/// Three tokens created at once share one place. Each of the three triggers puts its counter on
/// its own "that creature", never on the whole stack.
#[test]
fn each_token_entering_together_gets_one_counter_from_that_creature() {
    let (t, mut s) = large_game_of(&MUSTER_CARDS, MUSTER_DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let greeter = put_token_stack_on_battlefield(&t, &mut s, me, &GREETER, 1);
    cast_the_spell(&t, &mut s, "Test Muster", greeter);
    let mut counters: Vec<u64> = (s.battlefield().iter())
        .filter(|&&slot| slot != greeter)
        .flat_map(|&slot| {
            let each = s.counters_of(slot, CounterKind::PlusOne);
            (0..s.multiplicity(slot)).map(move |_| each)
        })
        .collect();
    counters.sort_unstable();
    assert_eq!(counters, [1, 1, 1]);
}
