// Generated from the card store by `just card header`: notes go below the end marker.
//! Kagemaro's Clutch {3}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -X/-X, where X is the number of cards in your hand.
// End of the generated card header.
// Provisional (unread 3b9b0af4f153, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KagemarosClutch
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&hand_of(&Players::You)),
                &Amount::Count(&hand_of(&Players::You)),
                PtSigns::Minus,
            )],
        })
        .where_x(),
    ])
    .card();
