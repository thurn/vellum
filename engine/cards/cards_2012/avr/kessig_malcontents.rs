// Generated from the card store by `just card header`: notes go below the end marker.
//! Kessig Malcontents {2}{R}
//! Creature — Human Warrior, 3/1
//!
//! When this creature enters, it deals damage to target player or planeswalker equal to the number
//! of Humans you control.
// End of the generated card header.
// Provisional (unread f877542ef989, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::KessigMalcontents
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Human),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
