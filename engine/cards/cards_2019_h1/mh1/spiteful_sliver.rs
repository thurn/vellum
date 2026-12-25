// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Sliver {2}{R}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have "Whenever this creature is dealt damage, it deals that much
//! damage to target player or planeswalker."
// End of the generated card header.
// Provisional (unread 10b59b1a2220, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SpitefulSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Carried,
        })])
    .card();
