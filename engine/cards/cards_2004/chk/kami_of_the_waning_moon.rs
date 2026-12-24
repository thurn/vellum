// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of the Waning Moon {2}{B}
//! Creature — Spirit, 1/1
//!
//! Flying
//! Whenever you cast a Spirit or Arcane spell, target creature gains fear until end of turn. (It
//! can't be blocked except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (unread 373d47b5c065, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfTheWaningMoon
    .keywords(Keywords::FLYING)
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
        &[Modification::AddKeywords(Keywords::FEAR)],
        Duration::EndOfTurn,
    ))])
    .card();
