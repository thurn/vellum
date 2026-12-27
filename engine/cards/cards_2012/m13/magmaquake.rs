// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmaquake {X}{R}{R}
//! Instant
//!
//! Magmaquake deals X damage to each creature without flying and each planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Magmaquake
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::AnyOf(&[
            Filter::All(&[creature(), Filter::Not(&Filter::Keywords(Keywords::FLYING))]),
            Filter::Types(Types::PLANESWALKER),
        ]))),
        amount: Amount::X,
    })])
    .card();
