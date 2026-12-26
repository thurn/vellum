// Generated from the card store by `just card header`: notes go below the end marker.
//! Fight with Fire {2}{R}
//! Sorcery
//!
//! Kicker {5}{R} (You may pay an additional {5}{R} as you cast this spell.)
//! Fight with Fire deals 5 damage to target creature. If this spell was kicked, it deals 10 damage
//! divided as you choose among any number of targets instead. (Those targets can include players
//! and planeswalkers.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::FightWithFire
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature().unless_paid(CastingKind::Kicker),
            TargetSpec::up_to(
                10,
                TargetKind::PermanentOrPlayer,
                Filter::Types(
                    Types::CREATURE
                        .union(Types::PLANESWALKER)
                        .union(Types::BATTLE),
                ),
            )
            .if_paid(CastingKind::Kicker),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Divided {
                    spec: SpecIx::new(1),
                    total: DividedTotal::Fixed(10),
                },
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{5}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
