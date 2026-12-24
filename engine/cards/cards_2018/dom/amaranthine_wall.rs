// Generated from the card store by `just card header`: notes go below the end marker.
//! Amaranthine Wall {4}
//! Artifact Creature — Wall, 0/6
//!
//! Defender
//! {2}: This creature gains indestructible until end of turn. (Damage and effects that say
//! "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread 22b65a6d5df0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmaranthineWall
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
