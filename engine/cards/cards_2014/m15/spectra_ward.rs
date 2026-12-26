// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectra Ward {3}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has protection from each color. This effect doesn't remove
//! Auras. (It can't be blocked, targeted, or dealt damage by anything that's white, blue, black,
//! red, or green.)
// End of the generated card header.
// Provisional (unread dcbf41adb325, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectraWard
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::Sparing(
                    &Protection::Colors(Colors::ALL),
                    SparedAuras::All,
                )),
            ],
        }),
    ])
    .card();
