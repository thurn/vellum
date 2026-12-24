// Generated from the card store by `just card header`: notes go below the end marker.
//! Advanced Hoverguard {3}{U}
//! Creature — Drone, 2/2
//!
//! Flying
//! {U}: This creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Provisional (unread db12fd5b0926, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdvancedHoverguard
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
