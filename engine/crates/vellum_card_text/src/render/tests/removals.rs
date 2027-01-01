//! Counters removed from the permanent or the player that one target may be: "you may remove a
//! counter from target permanent or opponent" and "remove up to five counters from target
//! permanent or opponent".

use crate::Ability;
use crate::definition::{CardDef, Face, card};
use crate::effect::build::{remove_up_to_counters, sequence, target, target_player};
use crate::effect::{Amount, Effect};
use crate::filter::Filter;
use crate::render::render;
use crate::target::{TargetKind, TargetSpec};
use vellum_card::CounterEffect;

const fn from_the_player(count: u8) -> Effect {
    Effect::Counters(CounterEffect::RemovePlayerCounters {
        player: target_player(),
        kind: None,
        count: Amount::Fixed(count),
        up_to: true,
    })
}

const TARGET: TargetSpec = TargetSpec::one(TargetKind::PermanentOrOpponent, Filter::Any);

static ONE: CardDef = card(
    "Test One",
    &[Face {
        abilities: &[Ability::spell().target(&TARGET).effect(&sequence(&[
            remove_up_to_counters(target(), None, 1),
            from_the_player(1),
        ]))],
        ..Face::EMPTY
    }],
);
static FIVE: CardDef = card(
    "Test Five",
    &[Face {
        abilities: &[Ability::spell().target(&TARGET).effect(&sequence(&[
            remove_up_to_counters(target(), None, 5),
            from_the_player(5),
        ]))],
        ..Face::EMPTY
    }],
);

#[test]
fn matching_removals_from_a_permanent_or_a_player_are_one_instruction() {
    assert_eq!(
        render(&ONE),
        "You may remove a counter from target permanent or opponent."
    );
    assert_eq!(
        render(&FIVE),
        "Remove up to five counters from target permanent or opponent."
    );
}
