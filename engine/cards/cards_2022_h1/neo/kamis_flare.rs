// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami's Flare {1}{R}
//! Instant
//!
//! Kami's Flare deals 3 damage to target creature or planeswalker. Kami's Flare also deals 2 damage
//! to that permanent's controller if you control a modified creature. (Equipment, Auras you
//! control, and counters are modifications.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamisFlare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Modified,
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &deal_damage_to(controller_of(target()), 2),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Permanent)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
