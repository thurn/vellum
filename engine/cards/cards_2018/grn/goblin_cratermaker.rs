// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Cratermaker {1}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! {1}, Sacrifice this creature: Choose one —
//! • This creature deals 2 damage to target creature.
//! • Destroy target colorless nonland permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinCratermaker
    .abilities(&[Ability::activated_modal(
        Cost::of(mana("{1}"), &[CostPart::SACRIFICE]),
        &Modal::choose_one(&[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(2),
                },
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Not(&Filter::Types(Types::LAND)), Filter::Colorless]),
                )],
            ),
        ]),
    )])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

