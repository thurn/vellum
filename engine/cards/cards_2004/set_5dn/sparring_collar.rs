// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparring Collar {2}
//! Artifact — Equipment
//!
//! Equipped creature has first strike.
//! {R}{R}: Attach this Equipment to target creature you control.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 0efd359889cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparringCollar
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::activated(Cost::mana(mana("{R}{R}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::equip(mana("{1}")),
    ])
    .card();
