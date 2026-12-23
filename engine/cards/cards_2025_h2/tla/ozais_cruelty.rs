// Generated from the card store by `just card header`: notes go below the end marker.
//! Ozai's Cruelty {2}{B}
//! Sorcery — Lesson
//!
//! Ozai's Cruelty deals 2 damage to target player. That player discards two cards.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OzaisCruelty
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            deal_damage_to(target_player(), 2),
            discard(target_player(), 2),
        ]))])
    .card();
