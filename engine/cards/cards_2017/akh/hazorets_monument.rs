// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazoret's Monument {3}
//! Legendary Artifact
//!
//! Red creature spells you cast cost {1} less to cast.
//! Whenever you cast a creature spell, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Phase draft 7643df32d77d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazoretsMonument
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .card();
