// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Locust {2}{B}
//! Creature — Insect Horror, 2/1
//!
//! Flying
//! When this creature enters, exile target card from an opponent's graveyard. If it was a creature
//! card, that player loses 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionLocust
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::graveyard_card(Filter::Whose(
            &Players::EachOpponent,
        )))
        .effect(&sequence(&[
            if_then(
                Condition::CardIs(target(), creature()),
                &lose_life(owner_of(target()), 1),
            ),
            exile(target()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
