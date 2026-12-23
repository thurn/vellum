// Generated from the card store by `just card header`: notes go below the end marker.
//! Gogo, Master of Mimicry {2}{U}
//! Legendary Creature — Wizard, 2/4
//!
//! {X}{X}, {T}: Copy target activated or triggered ability you control X times. You may choose new
//! targets for the copies. This ability can't be copied and X can't be 0. (Mana abilities can't be
//! targeted.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GogoMasterOfMimicry
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{X}"), &[CostPart::TAP]))
            .cant_be_copied()
            .x_not_zero()
            .target(&TargetSpec::one(
                TargetKind::Ability,
                Filter::Whose(&Players::You),
            ))
            .effect(&copy_spell_times(target(), Amount::X)),
    ])
    .card();
