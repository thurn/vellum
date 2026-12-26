// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloister Gargoyle {2}{W}
//! Artifact Creature — Gargoyle, 0/4
//!
//! When this creature enters, venture into the dungeon. (Enter the first room or advance to the
//! next room.)
//! As long as you've completed a dungeon, this creature gets +3/+0 and has flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloisterGargoyle
    .abilities(&[
        when_enters(&venture(you())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::CompletedDungeon(Players::You)),
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
