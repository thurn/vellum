// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivory Crane Netsuke {2}
//! Artifact
//!
//! At the beginning of your upkeep, if you have seven or more cards in hand, you gain 4 life.
// End of the generated card header.
// Provisional (unread 884efa724441, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IvoryCraneNetsuke
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .effect(&gain_life(you(), 4)),
    ])
    .card();
