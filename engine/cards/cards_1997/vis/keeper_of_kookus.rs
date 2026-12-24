// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of Kookus {R}
//! Creature — Goblin, 1/1
//!
//! {R}: This creature gains protection from red until end of turn.
// End of the generated card header.
// Provisional (unread 7f019a4a6725, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeperOfKookus
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddProtection(Protection::Colors(Colors::RED))],
            Duration::EndOfTurn,
        ))],
    )
    .card();
