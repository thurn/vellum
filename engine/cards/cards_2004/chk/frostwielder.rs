// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostwielder {2}{R}{R}
//! Creature — Human Shaman, 1/2
//!
//! If a creature dealt damage by this creature this turn would die, exile it instead.
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A creature this creature dealt damage to this turn.
const BURNED: Filter = Filter::All(&[creature(), Filter::DealtDamageByThisThisTurn]);

pub static CARD: CardDef = Printed::Frostwielder
    .abilities(&[
        Ability::replacing(&Replacement::dies_to(&BURNED, Zone::Exile)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
