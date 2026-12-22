// Generated from the card store by `just card header`: notes go below the end marker.
//! Light 'Em Up {1}{R}
//! Sorcery
//!
//! Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When
//! you do, copy this spell and you may choose a new target for the copy.)
//! Light 'Em Up deals 2 damage to target creature or planeswalker.
// End of the generated card header.
// Phase draft 5eaca39593ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightEmUp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .casting(&[CastingOption::Casualty(2)])
    .card();
