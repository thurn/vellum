// Generated from the card store by `just card header`: notes go below the end marker.
//! Towering-Wave Mystic {1}{U}
//! Creature — Merfolk Wizard, 2/1
//!
//! Whenever this creature deals damage, target player mills that many cards.
// End of the generated card header.
// Provisional (unread 1e23724d5f45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

pub static CARD: CardDef = Printed::ToweringWaveMystic
    .abilities(&[
        Ability::triggered(&Trigger::deals_in_all(Subject::This, Dealing::Any))
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Carried,
            }),
    ])
    .card();
