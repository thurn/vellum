// Generated from the card store by `just card header`: notes go below the end marker.
//! Scytheclaw {5}
//! Artifact — Equipment
//!
//! Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token,
//! then attach this to it.)
//! Equipped creature gets +1/+1.
//! Whenever equipped creature deals combat damage to a player, that player loses half their life,
//! rounded up.
//! Equip {3}
// End of the generated card header.
// Provisional (unread d068119e5292, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{PHYREXIAN_GERM, living_weapon};
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::Scytheclaw
    .abilities(&[
        living_weapon(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&Effect::LoseLife {
            player: that_player(),
            amount: Amount::Half {
                of: &Amount::Life(that_player()),
                round_up: true,
            },
        }),
        Ability::equip(mana("{3}")),
    ])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
