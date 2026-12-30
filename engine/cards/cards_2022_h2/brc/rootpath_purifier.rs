// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootpath Purifier {3}{G}
//! Creature — Elf Druid, 3/4
//!
//! Lands you control and land cards in your library are basic.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootpathPurifier
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(Filter::All(&[
            land(),
            yours(),
            Filter::AnyOf(&[
                Filter::InZone(Zone::Battlefield),
                Filter::InZone(Zone::Library),
            ]),
        ])),
        condition: None,
        modifications: &[Modification::AddSupertypes(Supertypes::BASIC)],
    })])
    .card();
