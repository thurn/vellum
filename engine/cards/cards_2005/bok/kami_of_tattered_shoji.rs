// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Tattered Shoji {4}{W}
//! Creature — Spirit, 2/5
//!
//! Whenever you cast a Spirit or Arcane spell, this creature gains flying until end of turn.
// End of the generated card header.
// Phase draft f9fe17773c54: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfTatteredShoji
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
