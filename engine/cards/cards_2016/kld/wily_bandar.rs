// Generated from the card store by `just card header`: notes go below the end marker.
//! Wily Bandar {G}
//! Creature — Cat Monkey, 1/1
//!
//! {2}{G}: This creature gains indestructible until end of turn. (Damage and effects that say
//! "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread ca7e4318b2c5, rulings, ui): `just set debt` says what is left to settle.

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
