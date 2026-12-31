// Generated from the card store by `just card header`: notes go below the end marker.
//! Voodoo Doll {6}
//! Artifact
//!
//! At the beginning of your upkeep, put a pin counter on this artifact.
//! At the beginning of your end step, if this artifact is untapped, destroy this artifact and it
//! deals damage to you equal to the number of pin counters on it.
//! {X}{X}, {T}: This artifact deals damage equal to the number of pin counters on it to any target.
//! X is the number of pin counters on this artifact.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const PINS: Amount = Amount::Counters(Objects::This, CounterKind::Pin);

pub static CARD: CardDef =
    Printed::VoodooDoll
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Pin, 1)),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped)))
                .recipient_first()
                .effect(&sequence(&[
                    destroy(this()),
                    Effect::DealDamage {
                        to: Recipients::Players(you()),
                        amount: PINS,
                    },
                ])),
            Ability::activated(Cost::of_parts(&[
                CostPart::GenericMana(&Amount::Times(2, &PINS)),
                CostPart::TAP,
            ]))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: PINS,
            }),
        ])
        .wordings(&[Wording::of(1).joined(&[Join::And]).refers(&[
            (1, Reference::Name),
            (2, Reference::It),
            (3, Reference::It),
        ])])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
