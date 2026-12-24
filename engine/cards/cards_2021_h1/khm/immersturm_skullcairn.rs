// Generated from the card store by `just card header`: notes go below the end marker.
//! Immersturm Skullcairn
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! {1}{B}{R}{R}, {T}, Sacrifice this land: It deals 3 damage to target player. That player discards
//! a card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 04748bd42639, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmersturmSkullcairn
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(
            mana("{1}{B}{R}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            deal_damage_to(target_player(), 3),
            discard(target_player(), 1),
        ])),
    ])
    .card();
