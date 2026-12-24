// Generated from the card store by `just card header`: notes go below the end marker.
//! Twisted Experiment {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/-1.
// End of the generated card header.
// Provisional (unread 7ee2cfc536a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwistedExperiment
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, -1)],
        }),
    ])
    .card();
