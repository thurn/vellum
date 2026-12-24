// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Getaway {3}{R}{W}
//! Sorcery
//!
//! Exile up to one target artifact or creature. Return it to the battlefield under its owner's
//! control at the beginning of the next end step.
//! Explosive Getaway deals 4 damage to each creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplosiveGetaway
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                delay_with(1, those()),
                Effect::DealDamage {
                    to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                    amount: Amount::Fixed(4),
                },
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
