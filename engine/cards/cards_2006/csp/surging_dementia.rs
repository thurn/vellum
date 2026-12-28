// Generated from the card store by `just card header`: notes go below the end marker.
//! Surging Dementia {1}{B}
//! Sorcery
//!
//! Ripple 4 (When you cast this spell, you may reveal the top four cards of your library. You may
//! cast spells with the same name as this spell from among those cards without paying their mana
//! costs. Put the rest on the bottom of your library.)
//! Target player discards a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurgingDementia
    .abilities(&[
        Ability::ripple(4),
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
    ])
    .card();
