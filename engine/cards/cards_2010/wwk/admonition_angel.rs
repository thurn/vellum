// Generated from the card store by `just card header`: notes go below the end marker.
//! Admonition Angel {3}{W}{W}{W}
//! Creature — Angel, 6/6
//!
//! Flying
//! Landfall — Whenever a land you control enters, you may exile target nonland permanent other than
//! this creature.
//! When this creature leaves the battlefield, return all cards exiled with it to the battlefield
//! under their owners' control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AdmonitionAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )
                .other(),
            )
            .effect(&may(you(), &exile_linked(target()))),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_battlefield(exiled_with_this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
