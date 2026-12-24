// Generated from the card store by `just card header`: notes go below the end marker.
//! Bastion Mastodon {5}
//! Artifact Creature — Elephant, 4/5
//!
//! {W}: This creature gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 81f39fe77ae1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BastionMastodon
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
