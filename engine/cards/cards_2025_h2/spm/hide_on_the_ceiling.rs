// Generated from the card store by `just card header`: notes go below the end marker.
//! Hide on the Ceiling {X}{U}
//! Instant
//!
//! Exile X target artifacts and/or creatures. Return the exiled cards to the battlefield under
//! their owners' control at the beginning of the next end step.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The delayed ability is ability 1. It carries every exiled card, and returns each one under
/// its owner's control.
pub static CARD: CardDef = Printed::HideOnTheCeiling
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
            ))
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
