// Generated from the card store by `just card header`: notes go below the end marker.
//! Luke Cage, Hero for Hire {2}{R}{R}
//! Legendary Creature — Human Mercenary Hero, 4/4
//!
//! Trample
//! At the beginning of combat on your turn, create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 84fed654eaed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::LukeCageHeroForHire
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
