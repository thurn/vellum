// Generated from the card store by `just card header`: notes go below the end marker.
//! Empyrial Armor {1}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 for each card in your hand.
// End of the generated card header.
// Provisional (unread f2d76c175fd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmpyrialArmor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
