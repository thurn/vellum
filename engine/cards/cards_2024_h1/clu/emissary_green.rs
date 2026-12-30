// Generated from the card store by `just card header`: notes go below the end marker.
//! Emissary Green {4}{G}
//! Legendary Creature — Human Advisor, 3/3
//!
//! Whenever Emissary Green attacks, starting with you, each player votes for profit or security.
//! You create a number of Treasure tokens equal to twice the number of profit votes. Put a number
//! of +1/+1 counters on each creature you control equal to the number of security votes.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const PROFIT: Amount = Amount::Votes(0);
const SECURITY: Amount = Amount::Votes(1);

pub static CARD: CardDef = Printed::EmissaryGreen
    .abilities(
        &[Ability::triggered(&Trigger::ATTACKS).effect(&Effect::vote(
            &["profit", "security"],
            &sequence(&[
                create_tokens_arriving(you(), &TREASURE, Amount::Times(2, &PROFIT), Arrival::NONE),
                Effect::AddCounters {
                    objects: permanents(creature_you_control()),
                    kind: CounterKind::PlusOne,
                    count: SECURITY,
                },
            ]),
        ))],
    )
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
