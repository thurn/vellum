// Generated from the card store by `just card header`: notes go below the end marker.
//! S.H.I.E.L.D. Flying Car {2}{U}
//! Artifact — Vehicle, 3/3
//!
//! Flash
//! Flying
//! When this Vehicle enters, exile up to one target creature you control. Return that card to the
//! battlefield under its owner's control at the beginning of the next end step.
//! Crew 1
// End of the generated card header.
// Provisional (unread f5619d816d61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SHIELDFlyingCar
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[exile(target()), delay_with(2, those())])),
        Ability::crew(1),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
