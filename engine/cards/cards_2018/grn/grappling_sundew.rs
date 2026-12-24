// Generated from the card store by `just card header`: notes go below the end marker.
//! Grappling Sundew {1}{G}
//! Creature — Plant, 0/4
//!
//! Defender, reach
//! {4}{G}: This creature gains indestructible until end of turn. (Damage and effects that say
//! "destroy" don't destroy this creature.)
// End of the generated card header.
// Provisional (unread 4d9b72fd5604, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrapplingSundew
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
