// Generated from the card store by `just card header`: notes go below the end marker.
//! Beregond of the Guard {3}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Whenever Beregond or another Human you control enters, creatures you control get +1/+1 and gain
//! vigilance until end of turn.
// End of the generated card header.
// Provisional (unread c6a5aa9370d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BeregondOfTheGuard
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
