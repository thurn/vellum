// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Spatter Analysis {B}{R}
//! Enchantment
//!
//! When this enchantment enters, it deals 3 damage to target creature an opponent controls.
//! Whenever one or more creatures die, mill a card and put a bloodstain counter on this
//! enchantment. Then sacrifice it if it has five or more bloodstain counters on it. When you do,
//! return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodSpatterAnalysis
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .batched()
            },
        )
        .joined(&[vellum_card::Join::And, vellum_card::Join::StopThen])
        .effect(&sequence(&[
            mill(you(), 1),
            add_counters(this(), CounterKind::Bloodstain, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Bloodstain),
                    Comparison::AtLeast,
                    Amount::Fixed(5),
                ),
                &sacrifice(this()),
            ),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target()))
            .joined(&[vellum_card::Join::And, vellum_card::Join::StopThen]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
