// Generated from the card store by `just card header`: notes go below the end marker.
//! Malleable Impostor {3}{U}
//! Creature — Faerie Shapeshifter, 0/0
//!
//! Flash
//! Flying
//! You may have this creature enter as a copy of a creature an opponent controls, except it's a
//! Faerie Shapeshifter in addition to its other types and it has flying.
// End of the generated card header.
// Provisional (unread aeb44ddf1ad5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalleableImpostor
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]),
        Some(ExceptIx::new(0)),
    ))])
    .excepts(&[CopyException(&[
        CopyChange::AddSubtype(Subtype::Faerie),
        CopyChange::AddSubtype(Subtype::Shapeshifter),
        CopyChange::AddKeywords(Keywords::FLYING),
    ])])
    .card();
