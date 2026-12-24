// Generated from the card store by `just card header`: notes go below the end marker.
//! Mantle of Tides {U}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+2.
//! Whenever you draw your second card each turn, attach this Equipment to target creature you
//! control.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 80ab5d71855a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MantleOfTides
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::equip(mana("{3}")),
    ])
    .card();
