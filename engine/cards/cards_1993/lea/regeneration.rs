// Generated from the card store by `just card header`: notes go below the end marker.
//! Regeneration {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! {G}: Regenerate enchanted creature. (The next time that creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread 348a8e074baf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Regeneration
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
