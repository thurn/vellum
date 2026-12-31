// Generated from the card store by `just card header`: notes go below the end marker.
//! Irini Sengir {2}{B}{B}
//! Legendary Creature — Vampire Dwarf, 2/2
//!
//! Green enchantment spells and white enchantment spells cost {2} more to cast.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IriniSengir
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::All(&[
            Filter::Types(Types::ENCHANTMENT),
            Filter::Colors(Colors::GREEN.union(Colors::WHITE)),
        ]),
        SpellCost::More(2),
    ))])
    .card();
