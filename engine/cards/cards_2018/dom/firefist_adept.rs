// Generated from the card store by `just card header`: notes go below the end marker.
//! Firefist Adept {4}{R}
//! Creature — Human Wizard, 3/3
//!
//! When this creature enters, it deals X damage to target creature an opponent controls, where X is
//! the number of Wizards you control.
// End of the generated card header.
// Provisional (unread 992c972468b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirefistAdept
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
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Wizard),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
