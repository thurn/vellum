// Generated from the card store by `just card header`: notes go below the end marker.
//! Sculptor of Winter {1}{G}
//! Snow Creature — Elf Rogue, 2/2
//!
//! {T}: Untap target snow land.
// End of the generated card header.
// Provisional (unread 14fc2fc209f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SculptorOfWinter
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::SNOW),
            ]),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
