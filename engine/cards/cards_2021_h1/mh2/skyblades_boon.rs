// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyblade's Boon {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has flying.
//! {2}{W}: Return Skyblade's Boon to its owner's hand. Activate only if Skyblade's Boon is on the
//! battlefield or in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkybladesBoon
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::activated(Cost::mana(mana("{2}{W}")))
            .in_zones(ZoneSet::BATTLEFIELD.union(ZoneSet::GRAVEYARD))
            .effect(&return_to_hand(this())),
    ])
    .card();
