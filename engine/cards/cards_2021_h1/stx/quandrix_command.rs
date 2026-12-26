// Generated from the card store by `just card header`: notes go below the end marker.
//! Quandrix Command {1}{G}{U}
//! Instant
//!
//! Choose two —
//! • Return target creature or planeswalker to its owner's hand.
//! • Counter target artifact or enchantment spell.
//! • Put two +1/+1 counters on target creature.
//! • Target player shuffles up to three target cards from their graveyard into their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuandrixCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::permanent(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]))],
            ),
            Mode::new(
                &counter(target()),
                &[TargetSpec::one(
                    TargetKind::Spell,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )],
            ),
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 2),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &shuffle_into(target_player(), nth_target(1)),
                &[
                    TargetSpec::player(),
                    TargetSpec::up_to(3, TargetKind::GraveyardCard, Filter::Any).owned_by_target(0),
                ],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
