// Generated from the card store by `just card header`: notes go below the end marker.
//! Liberate {1}{W}
//! Instant
//!
//! Exile target creature you control. Return that card to the battlefield under its owner's control
//! at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 5c8044fd0706, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Liberate
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
