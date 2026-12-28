// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Burn {1}{R}
//! Instant
//!
//! Essence Burn deals 5 damage to target black or green creature or planeswalker. If that permanent
//! would die this turn, exile it instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceBurn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                Filter::Colors(Colors::BLACK.union(Colors::GREEN)),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Permanent)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
