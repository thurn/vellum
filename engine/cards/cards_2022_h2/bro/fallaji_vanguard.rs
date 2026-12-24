// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallaji Vanguard {2}{R}{W}
//! Creature — Human Soldier, 2/3
//!
//! First strike
//! Whenever this creature or another creature you control enters, target creature gets +2/+0 until
//! end of turn.
// End of the generated card header.
// Provisional (unread cead565d9c34, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FallajiVanguard
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
