// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpseberry Cultivator {1}{B/G}{B/G}
//! Creature — Squirrel Warlock, 2/3
//!
//! At the beginning of combat on your turn, you may forage. (Exile three cards from your graveyard
//! or sacrifice a Food.)
//! Whenever you forage, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpseberryCultivator
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&may_pay_cost(you(), Cost::part(&CostPart::FORAGE))),
        Ability::triggered(&Trigger::FORAGES).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
