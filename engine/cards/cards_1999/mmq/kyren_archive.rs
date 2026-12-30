// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyren Archive {3}
//! Artifact — Book
//!
//! At the beginning of your upkeep, you may exile the top card of your library face down.
//! {5}, Discard your hand, Sacrifice this artifact: Put all cards exiled with this artifact into
//! their owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KyrenArchive
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownLinked(top_of_library(&you(), 1)),
            )),
        )),
        Ability::activated(Cost::of(
            mana("{5}"),
            &[CostPart::DiscardHand, CostPart::SACRIFICE],
        ))
        .effect(&return_to_hand(exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
