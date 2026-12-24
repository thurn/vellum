// Generated from the card store by `just card header`: notes go below the end marker.
//! River Sneak {1}{U}
//! Creature — Merfolk Warrior, 1/1
//!
//! This creature can't be blocked.
//! Whenever another Merfolk you control enters, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 1cef310fac38, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Merfolk),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RiverSneak
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&TRIGGER_0).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
