// Generated from the card store by `just card header`: notes go below the end marker.
//! Towering Thunderfist {4}{R}
//! Creature — Giant Soldier, 4/4
//!
//! {W}: This creature gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread bb7b2473603c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToweringThunderfist
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
