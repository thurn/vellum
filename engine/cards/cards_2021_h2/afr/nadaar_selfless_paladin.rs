// Generated from the card store by `just card header`: notes go below the end marker.
//! Nadaar, Selfless Paladin {2}{W}
//! Legendary Creature — Dragon Knight, 3/3
//!
//! Vigilance
//! Whenever Nadaar enters or attacks, venture into the dungeon. (Enter the first room or advance to
//! the next room.)
//! Other creatures you control get +1/+1 as long as you've completed a dungeon.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static VENTURES: Effect = venture(you());

pub static CARD: CardDef = Printed::NadaarSelflessPaladin
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&VENTURES),
        whenever_attacks(&VENTURES).in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(creature_you_control())),
            condition: Some(Condition::CompletedDungeon(Players::You)),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
