// Generated from the card store by `just card header`: notes go below the end marker.
//! Crab Umbra {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! {2}{U}: Untap enchanted creature.
//! Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and
//! destroy this Aura.)
// End of the generated card header.
// Provisional (unread 409dc9fb9168, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrabUmbra
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&Effect::Untap(Objects::AttachedTo)),
        Ability::umbra_armor(),
    ])
    .card();
