// Generated from the card store by `just card header`: notes go below the end marker.
//! Banshee {2}{B}{B}
//! Creature — Spirit, 0/1
//!
//! {X}, {T}: This creature deals half X damage, rounded down, to any target, and half X damage,
//! rounded up, to you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Banshee
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Half {
                        of: &Amount::X,
                        round_up: false,
                    },
                },
                Effect::DealDamage {
                    to: Recipients::Players(you()),
                    amount: Amount::Half {
                        of: &Amount::X,
                        round_up: true,
                    },
                },
            ]))],
    )
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
