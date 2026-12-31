// Generated from the card store by `just card header`: notes go below the end marker.
//! Necropolis {5}
//! Artifact Creature — Wall, 0/1
//!
//! Defender (This creature can't attack.)
//! Exile a creature card from your graveyard: Put X +0/+1 counters on this creature, where X is the
//! exiled card's mana value.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Necropolis
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::exile(
        1,
        Zone::Graveyard,
        Filter::Types(Types::CREATURE),
    )]))
    .effect(&Effect::AddCounters {
        objects: this(),
        kind: CounterKind::PlusZeroPlusOne,
        count: Amount::ManaValue(Objects::Paid(CostAction::Exile)),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
