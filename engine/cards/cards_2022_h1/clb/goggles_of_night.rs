// Generated from the card store by `just card header`: notes go below the end marker.
//! Goggles of Night {1}{U}
//! Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage to a player, scry 1, then draw a card. (To scry
//! 1, look at the top card of your library, then you may put that card on the bottom.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 9b7c8358bf35, rulings, ui): `just set debt` says what is left to settle.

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
