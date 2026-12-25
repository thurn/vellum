// Generated from the card store by `just card header`: notes go below the end marker.
//! Pentagram of the Ages {4}
//! Artifact
//!
//! {4}, {T}: The next time a source of your choice would deal damage to you this turn, prevent that
//! damage.
// End of the generated card header.
// Provisional (unread 8300d134d4b9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PentagramOfTheAges
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&prevent_damage(
            Recipients::Players(you()),
            Prevention::NextTime,
            Some(&Filter::Any),
            PreventSide::To,
            false,
        )),
    ])
    .card();
