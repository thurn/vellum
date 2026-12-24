// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladed Sentinel {4}
//! Artifact Creature — Construct, 2/4
//!
//! {W}: This creature gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 01dd424baafb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladedSentinel
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
