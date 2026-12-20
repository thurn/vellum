// Generated from the card store by `just card header`: notes go below the end marker.
//! Overgrowth {2}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! Whenever enchanted land is tapped for mana, its controller adds an additional {G}{G}.
// End of the generated card header.
// Phase draft 341b3fd60ac1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Overgrowth
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::mana_change(&ManaChange::Adds {
            tapped: Tapped::AttachedTo,
            added: Added::Of(ManaSet::of(ManaColor::Green, 2)),
        }),
    ])
    .card();
