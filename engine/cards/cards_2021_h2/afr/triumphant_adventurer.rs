// Generated from the card store by `just card header`: notes go below the end marker.
//! Triumphant Adventurer {W}{B}
//! Creature — Human Knight, 1/1
//!
//! Deathtouch
//! During your turn, this creature has first strike.
//! Whenever this creature attacks, venture into the dungeon. (Enter the first room or advance to
//! the next room.)
// End of the generated card header.
// Provisional (unread 7072ae282321, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriumphantAdventurer
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        whenever_attacks(&venture(you())),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
