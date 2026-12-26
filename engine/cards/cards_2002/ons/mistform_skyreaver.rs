// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistform Skyreaver {5}{U}{U}
//! Creature — Illusion, 6/6
//!
//! Flying
//! {1}: This creature becomes the creature type of your choice until end of turn.
// End of the generated card header.
// Provisional (unread ff4a09e50f07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistformSkyreaver
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: true,
            }],
            Duration::EndOfTurn,
        ))],
    )
    .wordings(&[Wording::of(0).refers(&[(1, Reference::The(ReferenceNoun::Creature))])])
    .card();
