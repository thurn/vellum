// Generated from the card store by `just card header`: notes go below the end marker.
//! Ore Gorger {3}{R}{R}
//! Creature — Spirit, 3/1
//!
//! Whenever you cast a Spirit or Arcane spell, you may destroy target nonbasic land.
// End of the generated card header.
// Provisional (unread f5ea4025e480, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OreGorger
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
        ]),
    ))
    .effect(&may(you(), &destroy(target())))])
    .card();
