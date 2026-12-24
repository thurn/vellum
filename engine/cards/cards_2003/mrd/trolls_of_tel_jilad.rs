// Generated from the card store by `just card header`: notes go below the end marker.
//! Trolls of Tel-Jilad {5}{G}{G}
//! Creature — Troll Shaman, 5/6
//!
//! {1}{G}: Regenerate target green creature.
// End of the generated card header.
// Provisional (unread 9f975138b6e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrollsOfTelJilad
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ]),
        ))
        .effect(&regenerate(target()))])
    .card();
