// Generated from the card store by `just card header`: notes go below the end marker.
//! Discordant Spirit {2}{B}{R}
//! Creature — Spirit, 2/2
//!
//! At the beginning of each end step, if it's an opponent's turn, put a +1/+1 counter on this
//! creature for each 1 damage dealt to you this turn.
//! At the beginning of your end step, remove all +1/+1 counters from this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscordantSpirit
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::During {
                turn: Some(Players::EachOpponent),
                point: TurnPoint::Step(TurnStep::End),
            })
            .effect(&Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Tally(Players::You, Tally::DamageTaken, Span::ThisTurn),
            }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&remove_all_counters_of_kind_from_this(CounterKind::PlusOne)),
    ])
    .card();
