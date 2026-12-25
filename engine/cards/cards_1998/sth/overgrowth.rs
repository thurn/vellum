// Generated from the card store by `just card header`: notes go below the end marker.
//! Overgrowth {2}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! Whenever enchanted land is tapped for mana, its controller adds an additional {G}{G}.
// End of the generated card header.
// Provisional (unread 4df00bfcfee5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Overgrowth
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::mana_change(&ManaChange::adds(
            Tapped::AttachedTo,
            Added::Of(ManaSet::of(ManaColor::Green, 2)),
        )),
    ])
    .card();
