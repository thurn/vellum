// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Lad, Young Avenger {2}{U/R}
//! Legendary Artifact Creature — Human Hero, 2/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Noncreature spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 57dec4dc0234, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronLadYoungAvenger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Not(&Filter::Types(Types::CREATURE)),
        SpellCost::Less(1),
    ))])
    .card();
