// Generated from the card store by `just card header`: notes go below the end marker.
//! Weaver of Lightning {2}{R}
//! Creature — Human Shaman, 1/4
//!
//! Reach (This creature can block creatures with flying.)
//! Whenever you cast an instant or sorcery spell, this creature deals 1 damage to target creature
//! an opponent controls.
// End of the generated card header.
// Phase draft 5abc3b2f472f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeaverOfLightning
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .card();
