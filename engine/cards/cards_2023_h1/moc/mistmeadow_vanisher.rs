// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistmeadow Vanisher {2}{W/U}
//! Creature — Kithkin Wizard, 3/2
//!
//! Whenever this creature becomes tapped, exile up to one target nonland, nontoken permanent.
//! Return that card to the battlefield under its owner's control at the beginning of the next end
//! step.
// End of the generated card header.
// Phase draft 54fd44b78dc1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistmeadowVanisher
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Not(&Filter::Token),
                ]),
            ))
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
