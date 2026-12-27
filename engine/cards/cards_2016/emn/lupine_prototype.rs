// Generated from the card store by `just card header`: notes go below the end marker.
//! Lupine Prototype {2}
//! Artifact Creature — Wolf Construct, 5/5
//!
//! This creature can't attack or block unless a player has no cards in hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A player has no cards in hand": the fewest cards in any player's hand is none.
const EMPTY_HAND: Condition = Condition::Compare(
    Amount::Fewest(
        Players::EachPlayer,
        &Amount::Count(&hand_of(&Players::You)),
    ),
    Comparison::AtMost,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::LupinePrototype
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackOrBlock(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&EMPTY_HAND))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
