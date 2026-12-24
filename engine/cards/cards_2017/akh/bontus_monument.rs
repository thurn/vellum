// Generated from the card store by `just card header`: notes go below the end marker.
//! Bontu's Monument {3}
//! Legendary Artifact
//!
//! Black creature spells you cast cost {1} less to cast.
//! Whenever you cast a creature spell, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Phase draft 7f41b14cd15d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BontusMonument
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ]),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
