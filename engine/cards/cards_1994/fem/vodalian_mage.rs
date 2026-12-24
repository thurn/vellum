// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Mage {2}{U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {U}, {T}: Counter target spell unless its controller pays {1}.
// End of the generated card header.
// Provisional (unread edfac49e266d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VodalianMage
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{1}")))],
    )
    .card();
