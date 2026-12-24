// Generated from the card store by `just card header`: notes go below the end marker.
//! Killian, Ink Duelist {W}{B}
//! Legendary Creature — Human Warlock, 2/2
//!
//! Lifelink
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Spells you cast that target a creature cost {2} less to cast.
// End of the generated card header.
// Provisional (unread 2168641c9fc4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillianInkDuelist
    .keywords(Keywords::LIFELINK.union(Keywords::MENACE))
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Targets {
            what: &Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            }),
            only: false,
        },
        SpellCost::Less(2),
    ))])
    .card();
