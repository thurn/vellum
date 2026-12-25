// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunscape Familiar {1}{W}
//! Creature — Wall, 0/3
//!
//! Defender (This creature can't attack.)
//! Green spells and blue spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread ebecc832e9de, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunscapeFamiliar
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::AnyOf(&[Filter::Colors(Colors::GREEN), Filter::Colors(Colors::BLUE)]),
        SpellCost::Less(1),
    ))])
    .card();
