// Generated from the card store by `just card header`: notes go below the end marker.
//! Firemantle Mage {2}{R}
//! Creature — Human Shaman Ally, 2/2
//!
//! Rally — Whenever this creature or another Ally you control enters, creatures you control gain
//! menace until end of turn. (A creature with menace can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Phase draft 0dc549ff8dd0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FiremantleMage
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::MENACE)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Rally")])
    .card();
