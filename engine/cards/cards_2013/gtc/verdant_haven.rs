// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Haven {2}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, you gain 2 life.
//! Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any
//! color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VerdantHaven
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&gain_life(you(), 2)),
        Ability::mana_change(&ManaChange::adds(Tapped::AttachedTo, Added::AnyColor(1))),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
