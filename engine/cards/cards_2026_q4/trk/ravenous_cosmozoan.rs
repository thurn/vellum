// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Cosmozoan {5}{R}
//! Creature — Fish, 3/3
//!
//! This spell costs {1} less to cast for each noncreature, nonland card in your graveyard.
//! Flying, haste
// End of the generated card header.
// Provisional (unread 79d2f68595b3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousCosmozoan
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::LessBy(&Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Not(&Filter::Types(Types::LAND)),
            ]),
        ))),
    ))
    .on_the_stack()])
    .card();
