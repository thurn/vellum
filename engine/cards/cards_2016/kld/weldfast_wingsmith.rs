// Generated from the card store by `just card header`: notes go below the end marker.
//! Weldfast Wingsmith {3}{U}
//! Creature — Human Artificer, 3/3
//!
//! Whenever an artifact you control enters, this creature gains flying until end of turn.
// End of the generated card header.
// Phase draft ad757e08f06f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WeldfastWingsmith
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
