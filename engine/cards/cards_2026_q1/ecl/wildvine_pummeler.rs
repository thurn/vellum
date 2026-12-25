// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildvine Pummeler {6}{G}
//! Creature — Giant Berserker, 6/5
//!
//! Vivid — This spell costs {1} less to cast for each color among permanents you control.
//! Reach, trample
// End of the generated card header.
// Provisional (unread 90e3a4455a65, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildvinePummeler
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Distinct(
            Quality::Color,
            &permanents(Filter::Whose(&Players::You)),
        )),
    ))
    .on_the_stack()])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();
