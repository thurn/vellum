// Generated from the card store by `just card header`: notes go below the end marker.
//! Precipitous Drop {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, venture into the dungeon. (Enter the first room or advance to the next
//! room.)
//! Enchanted creature gets -2/-2. It gets -5/-5 instead as long as you've completed a dungeon.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrecipitousDrop
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&venture(you())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Not(&Condition::CompletedDungeon(Players::You))),
            modifications: &[Modification::ModifyPt(-2, -2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::CompletedDungeon(Players::You)),
            modifications: &[Modification::ModifyPt(-5, -5)],
        })
        .in_paragraph_before(),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
