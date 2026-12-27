// Generated from the card store by `just card header`: notes go below the end marker.
//! Vessel of Malignity {1}{B}
//! Enchantment
//!
//! {1}{B}, Sacrifice this enchantment: Target opponent exiles two cards from their hand. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VesselOfMalignity
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose_cards_among(target_player(), hand_of(&target_player()), 2),
                exile(those()),
            ])),
    ])
    .card();
