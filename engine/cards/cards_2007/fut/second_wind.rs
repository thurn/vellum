// Generated from the card store by `just card header`: notes go below the end marker.
//! Second Wind {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! {T}: Tap enchanted creature.
//! {T}: Untap enchanted creature.
// End of the generated card header.
// Provisional (unread 66947caa7cc4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecondWind
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::TAP).effect(&Effect::Tap(Objects::AttachedTo)),
        Ability::activated(Cost::TAP).effect(&Effect::Untap(Objects::AttachedTo)),
    ])
    .card();
