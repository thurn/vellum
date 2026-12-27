// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Mantle {3}{W}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3.
//! Whenever enchanted creature deals combat damage to a player, double its controller's life total.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::CelestialMantle
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&Effect::SetLife {
            player: Players::ControllerOf(Objects::TriggeredOn),
            to: Amount::Times(
                2,
                &Amount::Life(Players::ControllerOf(Objects::TriggeredOn)),
            ),
        }),
    ])
    .card();
