// Generated from the card store by `just card header`: notes go below the end marker.
//! Hawkeye's Bow {R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has reach.
//! Whenever equipped creature becomes tapped, it deals 1 damage to each opponent.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread b0b9d469f91a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HawkeyesBow
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&damage_from(
                that_card(),
                &Recipients::Players(each_opponent()),
                Amount::Fixed(1),
            )),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
