// Generated from the card store by `just card header`: notes go below the end marker.
//! Neighborhood Guardian {1}{W}
//! Creature — Unicorn, 2/2
//!
//! Whenever another creature you control with power 2 or less enters, target creature you control
//! gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 8d94968eb67d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
);

pub static CARD: CardDef = Printed::NeighborhoodGuardian
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
