// Generated from the card store by `just card header`: notes go below the end marker.
//! Akoum Battlesinger {1}{R}
//! Creature — Human Berserker Ally, 1/1
//!
//! Haste
//! Whenever this creature or another Ally you control enters, you may have Ally creatures you
//! control get +1/+0 until end of turn.
// End of the generated card header.
// Phase draft c0317405183b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AkoumBattlesinger
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Ally),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ),
    ))])
    .card();
