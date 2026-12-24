// Generated from the card store by `just card header`: notes go below the end marker.
//! Rogue's Gloves {2}
//! Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage to a player, you may draw a card.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 660aee15a9ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::RoguesGloves
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&may(you(), &draw(you(), 1))),
        Ability::equip(mana("{2}")),
    ])
    .card();
