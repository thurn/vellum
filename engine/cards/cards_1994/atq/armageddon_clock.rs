// Generated from the card store by `just card header`: notes go below the end marker.
//! Armageddon Clock {6}
//! Artifact
//!
//! At the beginning of your upkeep, put a doom counter on this artifact.
//! At the beginning of your draw step, this artifact deals damage equal to the number of doom
//! counters on it to each player.
//! {4}: Remove a doom counter from this artifact. Any player may activate this ability but only
//! during any upkeep step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::ArmageddonClock
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Doom, 1)),
            Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You)).effect(
                &Effect::DealDamage {
                    to: Recipients::Players(Players::EachPlayer),
                    amount: Amount::Counters(Objects::This, CounterKind::Doom),
                },
            ),
            Ability::activated(Cost::mana(mana("{4}")))
                .effect(&remove_counters(this(), CounterKind::Doom, 1))
                .any_player()
                .only_if(&during(None, TurnPoint::Step(TurnStep::Upkeep))),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
