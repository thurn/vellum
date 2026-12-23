// Generated from the card store by `just card header`: notes go below the end marker.
//! Loran, Disciple of History {3}{W}
//! Legendary Creature — Human Artificer, 3/3
//!
//! Whenever Loran or another legendary creature you control enters, return target artifact card
//! from your graveyard to your hand.
// End of the generated card header.
// Phase draft 62c3bc2d561a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ])),
);

pub static CARD: CardDef = Printed::LoranDiscipleOfHistory
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
