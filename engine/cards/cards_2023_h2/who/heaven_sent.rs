// Generated from the card store by `just card header`: notes go below the end marker.
//! Heaven Sent {U}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Investigate.
//! III — This Saga deals 1 damage to each opponent. Then if an opponent has 0 or less life, draw
//! seven cards. Otherwise, exile this Saga and you may cast it this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::HeavenSent
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&investigate()),
        Ability::chapter(3).effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
            // Read as the ability resolves, before state-based actions see who has 0 life.
            if_else(
                Condition::Compare(
                    Amount::Fewest(Players::EachOpponent, &Amount::Life(Players::You)),
                    Comparison::AtMost,
                    Amount::Fixed(0),
                ),
                &draw(you(), 7),
                &sequence(&[
                    exile(this()),
                    permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::PLAIN),
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card()
    .creating(&[&crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
