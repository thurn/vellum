// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultimate Green Goblin {1}{B/R}{B/R}
//! Legendary Creature — Goblin Villain, 5/4
//!
//! At the beginning of your upkeep, discard a card, then create a Treasure token.
//! Mayhem {2}{B/R} (You may cast this card from your graveyard for {2}{B/R} if you discarded it
//! this turn. Timing rules still apply.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::UltimateGreenGoblin
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            discard(you(), 1),
            create_tokens(you(), &TREASURE, 1),
        ])),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{2}{B/R}"))])
    .card()
    .creating(&[&TREASURE]);
