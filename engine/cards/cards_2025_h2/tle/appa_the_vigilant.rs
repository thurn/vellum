// Generated from the card store by `just card header`: notes go below the end marker.
//! Appa, the Vigilant {5}{W}{W}
//! Legendary Creature — Bison Ally, 6/6
//!
//! Flying, vigilance
//! Whenever Appa or another Ally you control enters, creatures you control get +1/+1 and gain
//! flying and vigilance until end of turn.
// End of the generated card header.
// Provisional (unread f845821a3f1c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AppaTheVigilant
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
