// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherflux Conduit {6}
//! Artifact
//!
//! Whenever you cast a spell, you get an amount of {E} (energy counters) equal to the amount of
//! mana spent to cast that spell.
//! {T}, Pay fifty {E}: Draw seven cards. You may cast any number of spells from your hand without
//! paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherfluxConduit
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(
            &Effect::AddPlayerCounters {
                player: you(),
                kind: CounterKind::Energy,
                count: Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
            },
        ),
        Ability::activated(Cost::of(
            ManaCost::NONE,
            &[
                CostPart::TAP,
                CostPart::PayCounters(CounterKind::Energy, 50),
            ],
        ))
        .effect(&sequence(&[
            draw(you(), 7),
            may_cast_any_number_of_free(you(), hand_of(&Players::You)),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
