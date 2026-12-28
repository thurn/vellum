// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillar of the Paruns
//! Land
//!
//! {T}: Add one mana of any color. Spend this mana only to cast a multicolored spell.
// End of the generated card header.
// Provisional (unread 1ff77928432b, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillarOfTheParuns
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Multicolored,
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();
