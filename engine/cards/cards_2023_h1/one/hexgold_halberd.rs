// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexgold Halberd {1}{R}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! During your turn, equipped creature has first strike and trample.
//! Equip {2}{R}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{REBEL, for_mirrodin};

pub static CARD: CardDef = Printed::HexgoldHalberd
    .abilities(&[
        for_mirrodin(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(
                Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE),
            )],
        }),
        Ability::equip(mana("{2}{R}")),
    ])
    .card()
    .creating(&[&REBEL]);
