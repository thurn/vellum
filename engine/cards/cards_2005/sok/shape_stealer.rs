// Generated from the card store by `just card header`: notes go below the end marker.
//! Shape Stealer {U}{U}
//! Creature — Shapeshifter Spirit, 1/1
//!
//! Whenever this creature blocks or becomes blocked by a creature, this creature's base power and
//! toughness become equal to that creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShapeStealer
    .abilities(&[Ability::triggered(
        &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&modify(
        this(),
        &[Modification::SetBasePt(
            &Amount::Power(Objects::TriggeredOn),
            &Amount::Toughness(Objects::TriggeredOn),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
