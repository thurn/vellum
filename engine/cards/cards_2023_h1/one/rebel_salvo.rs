// Generated from the card store by `just card header`: notes go below the end marker.
//! Rebel Salvo {2}{R}
//! Instant
//!
//! Affinity for Equipment (This spell costs {1} less to cast for each Equipment you control.)
//! Rebel Salvo deals 5 damage to target creature or planeswalker. That permanent loses
//! indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RebelSalvo
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Whose(&Players::You),
            ])),
        ))),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ])))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(5),
                },
                modify(
                    target(),
                    &[Modification::LoseKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
