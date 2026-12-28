// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinstrike {3}{B}{R}
//! Instant
//!
//! Twinstrike deals 2 damage to each of two target creatures.
//! Hellbent — Destroy those creatures instead if you have no cards in hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Twinstrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &destroy(target()),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
        ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Hellbent")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
