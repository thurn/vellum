// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruesome Scourger {3}{B}{B}
//! Creature — Orc Warrior, 3/3
//!
//! When this creature enters, it deals damage to target opponent or planeswalker equal to the
//! number of creatures you control.
// End of the generated card header.
// Provisional (unread e3da7a86e01a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GruesomeScourger
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
