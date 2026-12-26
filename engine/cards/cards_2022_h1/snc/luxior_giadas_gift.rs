// Generated from the card store by `just card header`: notes go below the end marker.
//! Luxior, Giada's Gift {1}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each counter on it.
//! Equipped permanent isn't a planeswalker and is a creature in addition to its other types.
//! (Loyalty abilities can still be activated.)
//! Equip planeswalker {1}
//! Equip {3}
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LuxiorGiadasGift
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::AllCounters(&Objects::AttachedTo),
                &Amount::AllCounters(&Objects::AttachedTo),
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::RemoveTypes(Types::PLANESWALKER),
                Modification::AddTypes(Types::CREATURE),
            ],
        }),
        Ability::equip_planeswalker(mana("{1}")),
        Ability::equip(mana("{3}")),
    ])
    .card();
