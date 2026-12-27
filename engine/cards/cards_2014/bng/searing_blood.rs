// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Blood {R}{R}
//! Instant
//!
//! Searing Blood deals 2 damage to target creature. When that creature dies this turn, Searing
//! Blood deals 3 damage to the creature's controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearingBlood
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(2),
                },
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&deal_damage_to(controller_of(Objects::TriggeredOn), 3)),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (3, Reference::The(ReferenceNoun::Creature)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
