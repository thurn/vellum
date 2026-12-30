// Generated from the card store by `just card header`: notes go below the end marker.
//! High Seas {2}{U}
//! Enchantment
//!
//! Red creature spells and green creature spells cost {1} more to cast.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighSeas
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::AnyOf(&[
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ]),
        ]),
        SpellCost::More(1),
    ))])
    .card();
