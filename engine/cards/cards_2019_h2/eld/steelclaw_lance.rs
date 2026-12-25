// Generated from the card store by `just card header`: notes go below the end marker.
//! Steelclaw Lance {B}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2.
//! Equip Knight {1}
//! Equip {3}
// End of the generated card header.
// Provisional (unread 3303df898d96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "Equip Knight": a Knight you control.
static KNIGHT_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Subtype(Subtype::Knight),
]))];

pub static CARD: CardDef = Printed::SteelclawLance
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::equip_quality(&KNIGHT_YOU_CONTROL, mana("{1}")),
        Ability::equip(mana("{3}")),
    ])
    .card();
