// Generated from the card store by `just card header`: notes go below the end marker.
//! Duelist of Deep Faith {1}{W}
//! Creature — Phyrexian Soldier, 2/2
//!
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! During your turn, this creature has first strike.
// End of the generated card header.
// Provisional (unread 3afe6cd42f49, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuelistOfDeepFaith
    .abilities(&[
        Ability::toxic(1),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .card();
