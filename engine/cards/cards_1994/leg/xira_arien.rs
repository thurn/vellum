// Generated from the card store by `just card header`: notes go below the end marker.
//! Xira Arien {B}{R}{G}
//! Legendary Creature — Insect Wizard, 1/2
//!
//! Flying
//! {B}{R}{G}, {T}: Target player draws a card.
// End of the generated card header.
// Phase draft ccfafd2481f7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XiraArien
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}{R}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&draw(target_player(), 1)),
    ])
    .card();
