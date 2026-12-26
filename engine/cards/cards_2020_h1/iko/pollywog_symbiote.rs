// Generated from the card store by `just card header`: notes go below the end marker.
//! Pollywog Symbiote {1}{U}
//! Creature — Frog, 1/3
//!
//! Each creature spell you cast costs {1} less to cast if it has mutate.
//! Whenever you cast a creature spell, if it has mutate, draw a card, then discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PollywogSymbiote
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::All(&[creature(), Filter::HasMutate]),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::casts(Players::You, creature()))
            .only_if(&Condition::Is(Objects::TriggeredOn, Filter::HasMutate))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
