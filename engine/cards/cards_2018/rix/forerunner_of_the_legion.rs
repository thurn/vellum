// Generated from the card store by `just card header`: notes go below the end marker.
//! Forerunner of the Legion {2}{W}
//! Creature — Vampire Knight, 2/2
//!
//! When this creature enters, you may search your library for a Vampire card, reveal it, then
//! shuffle and put that card on top.
//! Whenever another Vampire you control enters, target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft cbeb6015f132: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Vampire),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ForerunnerOfTheLegion
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Subtype(Subtype::Vampire),
                Found::RevealOnTopAfterShuffle,
            ),
        )),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
