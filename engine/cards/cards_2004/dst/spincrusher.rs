// Generated from the card store by `just card header`: notes go below the end marker.
//! Spincrusher {2}
//! Artifact Creature — Construct, 0/2
//!
//! Whenever this creature blocks, put a +1/+1 counter on it.
//! Remove a +1/+1 counter from this creature: This creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 6afb00a36294, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spincrusher
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::PlusOne)])).effect(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
