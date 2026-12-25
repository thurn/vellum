// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Ogre {3}{B}{B}
//! Creature — Zombie Ogre, 3/5
//!
//! At the beginning of your end step, if a creature died this turn, venture into the dungeon.
//! (Enter the first room or advance to the next room.)
// End of the generated card header.
// Provisional (unread 921f455ca88b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZombieOgre
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&venture(you())),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
