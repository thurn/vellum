// Generated from the card store by `just card header`: notes go below the end marker.
//! Weldfast Monitor {3}
//! Artifact Creature — Lizard, 3/2
//!
//! {R}: This creature gains menace until end of turn.
// End of the generated card header.
// Provisional (unread e1eba2453262, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeldfastMonitor
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
