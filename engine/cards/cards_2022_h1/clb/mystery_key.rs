// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystery Key {1}{U}
//! Artifact — Equipment
//!
//! When equipped creature deals combat damage to a player, sacrifice this Equipment. If you do,
//! draw three cards.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread a17893296fb5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::MysteryKey
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            sacrifice(this()),
            if_then(Condition::Did, &draw(you(), 3)),
        ])),
        Ability::equip(mana("{1}")),
    ])
    .card();
