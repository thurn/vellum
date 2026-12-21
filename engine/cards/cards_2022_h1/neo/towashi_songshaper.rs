// Generated from the card store by `just card header`: notes go below the end marker.
//! Towashi Songshaper {1}{R}
//! Artifact Creature — Human Artificer, 2/2
//!
//! Whenever another artifact you control enters, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 1306b97f8fa3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TowashiSongshaper
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
