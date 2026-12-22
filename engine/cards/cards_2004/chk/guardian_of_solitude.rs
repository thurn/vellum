// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of Solitude {1}{U}
//! Creature — Spirit, 1/2
//!
//! Whenever you cast a Spirit or Arcane spell, target creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 893dc09f0046: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianOfSolitude
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
