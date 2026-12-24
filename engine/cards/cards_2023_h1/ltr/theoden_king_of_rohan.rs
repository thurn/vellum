// Generated from the card store by `just card header`: notes go below the end marker.
//! Théoden, King of Rohan {1}{R}{W}
//! Legendary Creature — Human Noble, 2/3
//!
//! Whenever Théoden or another Human you control enters, target creature gains double strike until
//! end of turn.
// End of the generated card header.
// Provisional (unread 550e782a738b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TheodenKingOfRohan
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
