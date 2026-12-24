// Generated from the card store by `just card header`: notes go below the end marker.
//! Glassworks {2}{R}
//! Enchantment — Room
//!
//! When you unlock this door, this Room deals 4 damage to target creature an opponent controls.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Shattered Yard {4}{R}
//! Enchantment — Room
//!
//! At the beginning of your end step, this Room deals 1 damage to each opponent.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::GlassworksShatteredYard,
    &halves(
        Printed::Glassworks.abilities(&[when_unlocked(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))]),
        Printed::ShatteredYard.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::You,
        ))
        .effect(&deal_damage_to(each_opponent(), 1))]),
    ),
));
