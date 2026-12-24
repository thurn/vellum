// Generated from the card store by `just card header`: notes go below the end marker.
//! Ember-Eye Wolf {1}{R}
//! Creature — Wolf, 1/2
//!
//! Haste
//! {1}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 53b1f9ac84ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberEyeWolf
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
