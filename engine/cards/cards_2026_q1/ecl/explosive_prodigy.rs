// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Prodigy {1}{R}
//! Creature — Elemental Sorcerer, 1/1
//!
//! Vivid — When this creature enters, it deals X damage to target creature an opponent controls,
//! where X is the number of colors among permanents you control.
// End of the generated card header.
// Provisional (unread 8bf4ac150253, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplosiveProdigy
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
        })])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();
