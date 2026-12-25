// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorough Investigation {2}{W}
//! Enchantment
//!
//! Whenever you attack, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice
//! this token: Draw a card.")
//! Whenever you sacrifice a Clue, venture into the dungeon. (Enter the first room or advance to the
//! next room.)
// End of the generated card header.
// Provisional (unread c857e6e89f4e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::ThoroughInvestigation
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&investigate()),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Clue)),
                )
            },
        )
        .effect(&venture(you())),
    ])
    .card()
    .creating(&[
        &crate::tokens::CLUE,
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
