// Generated from the card store by `just card header`: notes go below the end marker.
//! Felidar Umbra {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has lifelink.
//! {1}{W}: Attach this Aura to target creature you control.
//! Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and
//! destroy this Aura.)
// End of the generated card header.
// Provisional (unread f2a2f7e43d8a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FelidarUmbra
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::umbra_armor(),
    ])
    .card();
