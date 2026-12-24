// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutant Town Musicians {2}{R}
//! Creature — Mutant Bard Performer, 2/4
//!
//! Trample
//! Alliance — Whenever another creature you control enters, this creature gets +1/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 822deae21f1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MutantTownMusicians
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
