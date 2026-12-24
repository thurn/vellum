// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleaving Skyrider {2}{W}
//! Creature — Human Warrior, 2/2
//!
//! Flash
//! Kicker {2}{R} (You may pay an additional {2}{R} as you cast this spell.)
//! Flying
//! When this creature enters, if it was kicked, it deals X damage to any target, where X is the
//! number of attacking creatures.
// End of the generated card header.
// Provisional (unread 5257337ce749, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CleavingSkyrider
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .where_x()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
        })])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
