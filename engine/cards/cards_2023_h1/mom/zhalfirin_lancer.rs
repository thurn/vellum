// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhalfirin Lancer {2}{W}
//! Creature — Human Knight, 3/3
//!
//! Whenever another Knight you control enters, this creature gets +1/+1 and gains vigilance until
//! end of turn.
// End of the generated card header.
// Phase draft 2d7bd3075a83: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Knight),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ZhalfirinLancer
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
