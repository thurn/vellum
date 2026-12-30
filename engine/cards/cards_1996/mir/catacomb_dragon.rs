// Generated from the card store by `just card header`: notes go below the end marker.
//! Catacomb Dragon {4}{B}{B}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever this creature becomes blocked by a nonartifact, non-Dragon creature, that creature gets
//! -X/-0 until end of turn, where X is half the creature's power, rounded down.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HALF: Amount = Amount::Half {
    of: &Amount::Power(Objects::TriggeredOn),
    round_up: false,
};
const BLOCKER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Types(Types::ARTIFACT)),
    Filter::Not(&Filter::Subtype(Subtype::Dragon)),
]);

pub static CARD: CardDef = Printed::CatacombDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&const { Trigger::becomes_blocked_by(&BLOCKER) }).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::minus_pt_by(&HALF, &Amount::Fixed(0))],
            Duration::EndOfTurn,
        )),
    ])
    .card();
