// Generated from the card store by `just card header`: notes go below the end marker.
//! Mob Justice {1}{R}
//! Sorcery
//!
//! Mob Justice deals damage to target player or planeswalker equal to the number of creatures you
//! control.
// End of the generated card header.
// Provisional (unread bae1209eeb30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MobJustice
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
