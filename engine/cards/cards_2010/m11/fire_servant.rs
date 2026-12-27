// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Servant {3}{R}{R}
//! Creature — Elemental, 4/3
//!
//! If a red instant or sorcery spell you control would deal damage, it deals double that damage
//! instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireServant
    .abilities(&[Ability::replacing(&damage_times(
        &DamageMatch {
            source: Filter::All(&[
                Filter::Colors(Colors::RED),
                instant_or_sorcery(),
                Filter::InZone(Zone::Stack),
                yours(),
            ]),
            to: None,
            combat: None,
        },
        2,
    ))])
    .card();
