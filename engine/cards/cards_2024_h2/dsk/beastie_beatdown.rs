// Generated from the card store by `just card header`: notes go below the end marker.
//! Beastie Beatdown {R}{G}
//! Sorcery
//!
//! Choose target creature you control and target creature an opponent controls.
//! Delirium — If there are four or more card types among cards in your graveyard, put two +1/+1
//! counters on the creature you control.
//! The creature you control deals damage equal to its power to the creature an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::BeastieBeatdown
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&sequence(&[
            if_then(DELIRIUM, &add_counters(target(), CounterKind::PlusOne, 2)),
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            }),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
