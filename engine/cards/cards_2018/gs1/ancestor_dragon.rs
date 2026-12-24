// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestor Dragon {4}{W}{W}
//! Creature — Dragon, 5/6
//!
//! Flying
//! Whenever one or more creatures you control attack, you gain 1 life for each attacking creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestorDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::ANY,
    ))
    .effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&permanents(Filter::All(&[creature(), Filter::Attacking]))),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
