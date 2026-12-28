//! A target compared with the counters among permanents, when a stack of tokens has them.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{add_counters, gain_life, you};
use vellum_card::prelude::{creature_you_control, mana_value_at_most_amount, permanents};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CounterKind, Face, Filter, ManaCost, Players, TargetSpec, Types,
};

use crate::facade::{Candidates, CardTable, Choice, Decklist, Opt, Replay, Scratch, apply};

use super::LAND;
use super::stacks::{
    WHITE_TOKEN_SOURCE, activate_and_resolve, large_game_of, put_token_stack_on_battlefield,
    refresh_and_decide,
};

/// "{0}: Put a +1/+1 counter on each creature you control" and "{0}: You gain 1 life", the
/// latter aimed at a permanent with mana value at most the counters among yours.
static READER: CardDef = CardDef {
    name: "Test Counter Reader",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[
            Ability::activated(Cost::of(ManaCost::generic(0), &[])).effect(&add_counters(
                permanents(creature_you_control()),
                CounterKind::PlusOne,
                1,
            )),
            Ability::activated(Cost::of(ManaCost::generic(0), &[]))
                .target(&TargetSpec::permanent(mana_value_at_most_amount(
                    &Amount::AllCounters(&permanents(Filter::Whose(&Players::You))),
                )))
                .effect(&gain_life(you(), 1)),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static THREE_DROP: CardDef = CardDef {
    name: "Test Three Drop",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        cost: ManaCost::generic(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &WHITE_TOKEN_SOURCE, &READER, &THREE_DROP]);

const DECK: &Decklist = &[
    (48, "Test Land"),
    (4, "Test White Token Source"),
    (4, "Test Counter Reader"),
    (4, "Test Three Drop"),
];

/// Each token of a stack has its counters (see CR 122.1), so three tokens with one counter each
/// let a permanent with mana value 3 be targeted.
#[test]
fn each_token_of_a_stack_counts_toward_a_counter_total() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, me, &READER, 1);
    put_token_stack_on_battlefield(&t, &mut s, me, &WHITE_TOKEN_SOURCE, 3);
    let three = put_token_stack_on_battlefield(&t, &mut s, me, &THREE_DROP, 1);
    activate_and_resolve(&t, &mut s, 0);
    let d = refresh_and_decide(&t, &mut s);
    let aim = (0..d.len())
        .position(|i| {
            matches!(
                d.candidates.option(Choice(i as u16)),
                Some(Opt::Activate { .. })
            )
        })
        .expect("an ability")
        + 1;
    apply(
        &mut s,
        &t,
        &mut Scratch::new(),
        &mut Replay,
        Choice(aim as u16),
    );
    let d = refresh_and_decide(&t, &mut s);
    let Candidates::Objects(targets) = d.candidates else {
        panic!("expected targets: {d:?}");
    };
    assert!(targets.contains(three));
}
