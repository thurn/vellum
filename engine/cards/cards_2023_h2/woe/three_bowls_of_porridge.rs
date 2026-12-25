// Generated from the card store by `just card header`: notes go below the end marker.
//! Three Bowls of Porridge {2}
//! Artifact — Food
//!
//! {2}, {T}: Choose one that hasn't been chosen —
//! • This artifact deals 2 damage to target creature.
//! • Tap target creature.
//! • Sacrifice this artifact. You gain 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreeBowlsOfPorridge
    .abilities(&[Ability::activated_modal(
        Cost::of(mana("{2}"), &[CostPart::TAP]),
        &Modal::choose(
            ModeCount::ONE_UNCHOSEN,
            &[
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(2),
                    },
                    &[TargetSpec::creature()],
                ),
                Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
                Mode::new(&sequence(&[sacrifice(this()), gain_life(you(), 3)]), &[]),
            ],
        ),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
