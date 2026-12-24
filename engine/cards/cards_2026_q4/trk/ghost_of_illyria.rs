// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost of Illyria {3}{W}
//! Creature — Elemental Spirit, 3/3
//!
//! Flying
//! When this creature enters, exile up to one other target nonland permanent you control. Return
//! that card to the battlefield under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 3fe2f42f1354, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostOfIllyria
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Not(&Filter::Types(Types::LAND)),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
