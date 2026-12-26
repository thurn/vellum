// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Legs {U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +0/+2 as long as it's a Pirate. Otherwise, it gets -2/-0.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const PIRATE: Condition = Condition::Is(Objects::AttachedTo, Filter::Subtype(Subtype::Pirate));

pub static CARD: CardDef = Printed::SeaLegs
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(PIRATE),
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Not(&PIRATE)),
            modifications: &[Modification::ModifyPt(-2, 0)],
        }),
    ])
    .card();
