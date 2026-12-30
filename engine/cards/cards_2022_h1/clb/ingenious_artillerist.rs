// Generated from the card store by `just card header`: notes go below the end marker.
//! Ingenious Artillerist {2}{R}
//! Creature — Human Artificer, 3/1
//!
//! Whenever one or more artifacts you control enter, this creature deals that much damage to each
//! opponent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::IngeniousArtillerist
    .abilities(&[Ability::triggered(
        &Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
        )
        .batched(),
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Players(Players::EachOpponent),
        amount: Amount::Carried,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
