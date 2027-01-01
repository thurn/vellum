// Generated from the card store by `just card header`: notes go below the end marker.
//! Flourishing Grapple {G}
//! Instant
//!
//! Target creature or planeswalker an opponent controls that's red or white loses all abilities
//! until end of turn. Target creature you control deals damage equal to its power to that
//! permanent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RED_OR_WHITE: Filter =
    Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::WHITE)]);

pub static CARD: CardDef = Printed::FlourishingGrapple
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                Filter::Whose(&Players::EachOpponent),
                RED_OR_WHITE,
            ])),
            TargetSpec::permanent(creature_you_control()),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::LoseAllAbilities],
                Duration::EndOfTurn,
            ),
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: nth_target(1),
                to: &Recipients::Permanents(target()),
                amount: Amount::Power(nth_target(1)),
            }),
        ]))])
    .card();
