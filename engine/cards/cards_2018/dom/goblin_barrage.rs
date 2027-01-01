// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Barrage {3}{R}
//! Sorcery
//!
//! Kicker—Sacrifice an artifact or Goblin. (You may sacrifice an artifact or Goblin in addition to
//! any other costs as you cast this spell.)
//! Goblin Barrage deals 4 damage to target creature. If this spell was kicked, it also deals 4
//! damage to target player or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GoblinBarrage
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            )
            .if_paid(CastingKind::Kicker),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (Recipients::Permanents(target()), Amount::Fixed(4)),
                    (Recipients::target(SpecIx::new(1)), Amount::Fixed(4)),
                ],
            }),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
        ))])
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Subtype(Subtype::Goblin),
        ]))],
    }])
    .card();
