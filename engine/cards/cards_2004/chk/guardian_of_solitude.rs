// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of Solitude {1}{U}
//! Creature — Spirit, 1/2
//!
//! Whenever you cast a Spirit or Arcane spell, target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 893dc09f0046, rulings, ui): `just set debt` says what is left to settle.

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
