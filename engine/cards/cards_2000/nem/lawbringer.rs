// Generated from the card store by `just card header`: notes go below the end marker.
//! Lawbringer {2}{W}
//! Creature — Kor Rebel, 2/2
//!
//! {T}, Sacrifice this creature: Exile target red creature.
// End of the generated card header.
// Provisional (unread a6634fa5b51f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lawbringer
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
        ))
        .effect(&exile(target()))])
    .card();
