// Generated from the card store by `just card header`: notes go below the end marker.
//! The Unagi of Kyoshi Island {3}{U}{U}
//! Legendary Creature — Serpent, 5/5
//!
//! Flash
//! Ward—Waterbend {4}. (Whenever this creature becomes the target of a spell or ability an opponent
//! controls, counter it unless that player pays {4}. They can tap their artifacts and creatures to
//! help. Each one pays for {1}.)
//! Whenever an opponent draws their second card each turn, you draw two cards.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheUnagiOfKyoshiIsland
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::ward(Cost::of(ManaCost::generic(4), &[CostPart::waterbend(4)])),
        Ability::triggered(&const { Trigger::draws_nth(Players::EachOpponent, 2) })
            .effect(&draw(you(), 2)),
    ])
    .card();
