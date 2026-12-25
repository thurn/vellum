// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin War Strike {R}
//! Sorcery
//!
//! Goblin War Strike deals damage to target player or planeswalker equal to the number of Goblins
//! you control.
// End of the generated card header.
// Provisional (unread 134e9175d031, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GoblinWarStrike
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Goblin),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
