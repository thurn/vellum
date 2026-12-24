// Generated from the card store by `just card header`: notes go below the end marker.
//! Caustic Crawler {3}{B}{B}
//! Creature — Insect, 4/3
//!
//! Landfall — Whenever a land you control enters, you may have target creature get -1/-1 until end
//! of turn.
// End of the generated card header.
// Provisional (unread 1700ecb74982, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CausticCrawler
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();
