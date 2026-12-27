// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaws of Stone {5}{R}
//! Sorcery
//!
//! Jaws of Stone deals X damage divided as you choose among any number of targets, where X is the
//! number of Mountains you control as you cast this spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MOUNTAINS: Amount = Amount::AsCast(&Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Mountain),
    yours(),
]))));

pub static CARD: CardDef = Printed::JawsOfStone
    .abilities(&[Ability::spell()
        .where_x()
        .target(&const { TargetSpec::any_target().range(0, u8::MAX) })
        .effect(&Effect::DealDamage {
            to: Recipients::target(vellum_card::SpecIx::new(0)),
            amount: Amount::Divided {
                spec: vellum_card::SpecIx::new(0),
                total: vellum_card::effect::DividedTotal::Of(&MOUNTAINS),
            },
        })])
    .card();
