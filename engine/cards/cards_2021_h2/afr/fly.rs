// Generated from the card store by `just card header`: notes go below the end marker.
//! Fly {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying and "Whenever this creature deals combat damage to a player,
//! venture into the dungeon." (Enter the first room or advance to the next room.)
// End of the generated card header.
// Provisional (unread c96b27c458b4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fly
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::FLYING),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&venture(you())),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
