// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodletter Quill {3}
//! Artifact
//!
//! {2}, {T}, Put a blood counter on this artifact: Draw a card, then you lose 1 life for each blood
//! counter on this artifact.
//! {U}{B}: Remove a blood counter from this artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodletterQuill
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::This(CostAction::PutCounters(CounterKind::Blood, 1)),
            ],
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            Effect::LoseLife {
                player: you(),
                amount: Amount::Counters(Objects::This, CounterKind::Blood),
            },
        ])),
        Ability::activated(Cost::mana(mana("{U}{B}"))).effect(&remove_counters(
            this(),
            CounterKind::Blood,
            1,
        )),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
