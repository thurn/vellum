// Generated from the card store by `just card header`: notes go below the end marker.
//! Flaming Fist {2}{W}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever this creature attacks, it gains double strike until
//! end of turn."
// End of the generated card header.
// Provisional (unread 124a4f31199b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamingFist
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[whenever_attacks(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
