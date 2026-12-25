// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel of the Pearl Trident {4}{U}
//! Creature — Merfolk Soldier, 3/3
//!
//! Flash
//! When this creature enters, you may exile target historic permanent you control. If you do,
//! return that card to the battlefield under its owner's control at the beginning of the next end
//! step. (Artifacts, legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread a43337192457, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SentinelOfThePearlTrident
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Whose(&Players::You), Filter::Historic]),
            ))
            .effect(&sequence(&[
                may(you(), &exile(target())),
                if_then(Condition::Did, &delay_with(1, those())),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
