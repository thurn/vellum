// Generated from the card store by `just card header`: notes go below the end marker.
//! Fates' Reversal {1}{B}
//! Sorcery
//!
//! Return up to one target creature card from your graveyard to your hand. Venture into the
//! dungeon. (Enter the first room or advance to the next room.)
// End of the generated card header.
// Provisional (unread 80f061a634cc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatesReversal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[return_to_hand(target()), venture(you())]))])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
