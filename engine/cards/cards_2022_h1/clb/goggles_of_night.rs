// Generated from the card store by `just card header`: notes go below the end marker.
//! Goggles of Night {1}{U}
//! Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage to a player, scry 1, then draw a card. (To scry
//! 1, look at the top card of your library, then you may put that card on the bottom.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 9b7c8358bf35: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::GogglesOfNight
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[scry(you(), 1), draw(you(), 1)])),
        Ability::equip(mana("{2}")),
    ])
    .card();
