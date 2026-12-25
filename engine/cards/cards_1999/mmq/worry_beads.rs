// Generated from the card store by `just card header`: notes go below the end marker.
//! Worry Beads {3}
//! Artifact
//!
//! At the beginning of each player's upkeep, that player mills a card.
// End of the generated card header.
// Provisional (unread c770be0713af, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorryBeads
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&mill(that_player(), 1)),
    ])
    .card();
