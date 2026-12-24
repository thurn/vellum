// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightbringer {2}{W}
//! Creature — Kor Rebel, 2/2
//!
//! {T}, Sacrifice this creature: Exile target black creature.
// End of the generated card header.
// Provisional (unread 5b6ca30c9808, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lightbringer
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
