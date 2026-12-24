// Generated from the card store by `just card header`: notes go below the end marker.
//! Witches' Eye {1}
//! Artifact — Equipment
//!
//! Equipped creature has "{1}, {T}: Scry 1." (To scry 1, look at the top card of your library, then
//! you may put that card on the bottom.)
//! Equip {1}
// End of the generated card header.
// Provisional (unread f6d7eb7fba79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchesEye
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&scry(you(), 1))])
    .card();
