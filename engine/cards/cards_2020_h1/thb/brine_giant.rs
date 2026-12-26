// Generated from the card store by `just card header`: notes go below the end marker.
//! Brine Giant {6}{U}
//! Creature — Giant, 5/6
//!
//! Affinity for enchantments (This spell costs {1} less to cast for each enchantment you control.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AFFINITY_FOR_ENCHANTMENTS: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ]))));

pub static CARD: CardDef = Printed::BrineGiant
    .abilities(&[Ability::affinity(&AFFINITY_FOR_ENCHANTMENTS)])
    .card();
