// Generated from the card store by `just card header`: notes go below the end marker.
//! Lantern Scout {2}{W}
//! Creature — Human Scout Ally, 3/2
//!
//! Rally — Whenever this creature or another Ally you control enters, creatures you control gain
//! lifelink until end of turn.
// End of the generated card header.
// Phase draft a9f2f92dcf96: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::LanternScout
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::LIFELINK)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Rally")])
    .card();
