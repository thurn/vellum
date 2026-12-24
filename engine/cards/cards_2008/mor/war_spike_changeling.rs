// Generated from the card store by `just card header`: notes go below the end marker.
//! War-Spike Changeling {3}{R}
//! Creature — Shapeshifter, 3/3
//!
//! Changeling (This card is every creature type.)
//! {R}: This creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread b34f0e060754, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarSpikeChangeling
    .keywords(Keywords::CHANGELING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
