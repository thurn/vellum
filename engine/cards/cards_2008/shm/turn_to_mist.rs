// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn to Mist {1}{W/U}
//! Instant
//!
//! Exile target creature. Return that card to the battlefield under its owner's control at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (unread d4e6614bb9de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurnToMist
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
