// Generated from the card store by `just card header`: notes go below the end marker.
//! Brushfire Elemental {R}{G}
//! Creature — Elemental, 1/1
//!
//! Haste
//! This creature can't be blocked by creatures with power 2 or less.
//! Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft dfcbb856ffc4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BrushfireElemental
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
