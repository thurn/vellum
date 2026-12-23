// Generated from the card store by `just card header`: notes go below the end marker.
//! Nova Hellkite {3}{R}{R}
//! Creature — Dragon, 4/5
//!
//! Flying, haste
//! When this creature enters, it deals 1 damage to target creature an opponent controls.
//! Warp {2}{R} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Phase draft 7eff36ab6b67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NovaHellkite
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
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
        })])
    .casting(&[CastingOption::warp(mana("{2}{R}"))])
    .card();
