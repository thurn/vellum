// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimbus Wings {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+2 and has flying.
// End of the generated card header.
// Phase draft b49c92c578e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimbusWings
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
