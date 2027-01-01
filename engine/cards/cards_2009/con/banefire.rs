// Generated from the card store by `just card header`: notes go below the end marker.
//! Banefire {X}{R}
//! Sorcery
//!
//! Banefire deals X damage to any target.
//! If X is 5 or more, this spell can't be countered and the damage can't be prevented.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const X_IS_FIVE: Condition = Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(5));

pub static CARD: CardDef = Printed::Banefire
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&if_else(
                X_IS_FIVE,
                &Effect::Damage(DamageInstruction::DealDamageUnpreventable {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::X,
                }),
                &Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::X,
                },
            )),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        })
        .only_if(&X_IS_FIVE),
    ])
    .card();
