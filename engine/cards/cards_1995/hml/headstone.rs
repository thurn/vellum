// Generated from the card store by `just card header`: notes go below the end marker.
//! Headstone {1}{B}
//! Instant
//!
//! Exile target card from a graveyard.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread 831a4170d8d6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Headstone
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&sequence(&[exile(target()), delay(1)])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
