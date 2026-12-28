// Generated from the card store by `just card header`: notes go below the end marker.
//! Coalition Relic {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {T}: Put a charge counter on this artifact.
//! At the beginning of your first main phase, remove all charge counters from this artifact. Add
//! one mana of any color for each charge counter removed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoalitionRelic
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::triggered(&Trigger::first_step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[
                remove_all_counters_of_kind_from_this(CounterKind::Charge),
                Effect::Mana(ManaGain::InAnyCombination {
                    player: you(),
                    amount: Amount::ThatMany,
                    colors: Colors::ALL,
                }),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
