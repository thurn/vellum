// Generated from the card store by `just card header`: notes go below the end marker.
//! Meteor Shower {X}{X}{R}
//! Sorcery
//!
//! Meteor Shower deals X plus 1 damage divided as you choose among any number of targets.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::MeteorShower
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(0, u8::MAX))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Divided {
                spec: SpecIx::new(0),
                total: DividedTotal::Of(&Amount::Plus(1, &Amount::X)),
            },
        })])
    .card();
