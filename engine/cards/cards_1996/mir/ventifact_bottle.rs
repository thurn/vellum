// Generated from the card store by `just card header`: notes go below the end marker.
//! Ventifact Bottle {3}
//! Artifact
//!
//! {X}{1}, {T}: Put X charge counters on this artifact. Activate only as a sorcery.
//! At the beginning of your first main phase, if this artifact has a charge counter on it, tap it
//! and remove all charge counters from it. Add {C} for each charge counter removed this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VentifactBottle
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{1}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .effect(&Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Charge,
                count: Amount::X,
            }),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Charge),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                Effect::Tap(this()),
                Effect::Counters(CounterEffect::RemoveCounters {
                    objects: this(),
                    kind: Some(CounterKind::Charge),
                    count: Amount::Counters(Objects::This, CounterKind::Charge),
                    up_to: false,
                }),
                add_mana_of_kind(you(), ManaColor::Colorless, Amount::ThatMany),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
