// Generated from the card store by `just card header`: notes go below the end marker.
//! Deceptive Frostkite {U}{U}
//! Creature — Dragon, 1/1
//!
//! Flying
//! You may have this creature enter as a copy of a creature you control with power 4 or greater,
//! except it's a Dragon in addition to its other types and it has flying.
// End of the generated card header.
// Provisional (unread af13de1aad8b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeceptiveFrostkite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            power_at_least(4),
        ]),
        Some(ExceptIx::new(0)),
    ))])
    .excepts(&[CopyException(&[
        CopyChange::AddSubtype(Subtype::Dragon),
        CopyChange::AddKeywords(Keywords::FLYING),
    ])])
    .card();
