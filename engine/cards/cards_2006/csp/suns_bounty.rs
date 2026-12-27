// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun's Bounty {1}{W}
//! Instant
//!
//! You gain 4 life.
//! Recover {1}{W} (When a creature is put into your graveyard from the battlefield, you may pay
//! {1}{W}. If you do, return this card from your graveyard to your hand. Otherwise, exile this
//! card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunsBounty
    .abilities(&[
        Ability::spell().effect(&gain_life(you(), 4)),
        Ability::recover(Cost::mana(mana("{1}{W}"))),
    ])
    .card();
