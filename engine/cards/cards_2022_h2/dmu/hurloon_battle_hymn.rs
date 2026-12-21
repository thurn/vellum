// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurloon Battle Hymn {2}{R}
//! Instant
//!
//! Kicker {W} (You may pay an additional {W} as you cast this spell.)
//! Hurloon Battle Hymn deals 4 damage to target creature or planeswalker. If this spell was kicked,
//! you gain 4 life.
// End of the generated card header.
// Phase draft 88774f7ba0b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HurloonBattleHymn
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
                amount: Amount::Fixed(4),
            },
            if_then(Condition::Paid(CastingKind::Kicker), &gain_life(you(), 4)),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
