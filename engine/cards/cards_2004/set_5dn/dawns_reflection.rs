// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawn's Reflection {3}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! Whenever enchanted land is tapped for mana, its controller adds an additional two mana in any
//! combination of colors.
// End of the generated card header.
// Provisional (unread e7ddf725f155, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnsReflection
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::mana_change(&ManaChange::adds(Tapped::AttachedTo, Added::AnyColor(2))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
