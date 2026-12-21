// Generated from the card store by `just card header`: notes go below the end marker.
//! Wily Bandar {G}
//! Creature — Cat Monkey, 1/1
//!
//! {2}{G}: This creature gains indestructible until end of turn. (Damage and effects that say
//! "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft ca7e4318b2c5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WilyBandar
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
