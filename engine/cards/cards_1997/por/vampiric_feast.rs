// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampiric Feast {5}{B}{B}
//! Sorcery
//!
//! Vampiric Feast deals 4 damage to any target and you gain 4 life.
// End of the generated card header.
// Provisional (unread 68f1190d8328, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampiricFeast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(4),
            gain_life(you(), 4),
        ]))])
    .card();
