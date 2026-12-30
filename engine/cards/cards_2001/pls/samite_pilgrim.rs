// Generated from the card store by `just card header`: notes go below the end marker.
//! Samite Pilgrim {1}{W}
//! Creature — Human Cleric, 1/1
//!
//! Domain — {T}: Prevent the next X damage that would be dealt to target creature this turn, where
//! X is the number of basic land types among lands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Objects = permanents(Filter::All(&[land(), yours()]));

pub static CARD: CardDef = Printed::SamitePilgrim
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&prevent_damage(
            Recipients::Permanents(target()),
            Prevention::NextAmount(&Amount::Distinct(Quality::BasicLandType, &LANDS)),
            None,
            PreventSide::To,
            false,
        ))
        .domain()])
    .card();
