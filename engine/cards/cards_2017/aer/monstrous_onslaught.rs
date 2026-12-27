// Generated from the card store by `just card header`: notes go below the end marker.
//! Monstrous Onslaught {3}{G}{G}
//! Sorcery
//!
//! Monstrous Onslaught deals X damage divided as you choose among any number of target creatures,
//! where X is the greatest power among creatures you control as you cast this spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::MonstrousOnslaught
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(0, u8::MAX))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Divided {
                spec: SpecIx::new(0),
                total: DividedTotal::Of(&Amount::Greatest(
                    Stat::Power,
                    &permanents(creature_you_control()),
                )),
            },
        })])
    .card();
