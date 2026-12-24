// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Tattered Shoji {4}{W}
//! Creature — Spirit, 2/5
//!
//! Whenever you cast a Spirit or Arcane spell, this creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread f9fe17773c54, rulings, ui): `just set debt` says what is left to settle.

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
