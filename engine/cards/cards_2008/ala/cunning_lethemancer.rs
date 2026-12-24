// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Lethemancer {2}{B}
//! Creature — Human Wizard, 2/2
//!
//! At the beginning of your upkeep, each player discards a card.
// End of the generated card header.
// Provisional (unread e724a1c9e2f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CunningLethemancer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&discard(each_player(), 1)),
    ])
    .card();
