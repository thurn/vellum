// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefield Medic {1}{W}
//! Creature — Human Cleric, 1/1
//!
//! {T}: Prevent the next X damage that would be dealt to target creature this turn, where X is the
//! number of Clerics on the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Prevention;

pub static CARD: CardDef = Printed::BattlefieldMedic
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&prevent_damage(
            Recipients::Permanents(target()),
            Prevention::NextAmount(&Amount::Count(&permanents(Filter::Subtype(
                Subtype::Cleric,
            )))),
            None,
            PreventSide::To,
            false,
        ))])
    .card();
