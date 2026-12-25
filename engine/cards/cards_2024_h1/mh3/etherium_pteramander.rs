// Generated from the card store by `just card header`: notes go below the end marker.
//! Etherium Pteramander {B}
//! Artifact Creature — Salamander Drake, 1/1
//!
//! Flying
//! This creature can block only creatures with flying.
//! {6}{B}: Adapt 4. This ability costs {1} less to activate for each other artifact you control.
//! (If this creature has no +1/+1 counters on it, put four +1/+1 counters on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtheriumPteramander
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::Keywords(Keywords::FLYING),
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{6}{B}")))
            .costs_less_by(&Amount::Count(&Objects::Other(&permanents(Filter::All(
                &[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)],
            )))))
            .effect(&Effect::Adapt(4)),
    ])
    .card();
