// Generated from the card store by `just card header`: notes go below the end marker.
//! Drossclaw {1}{B}
//! Artifact — Equipment
//!
//! Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token,
//! then attach this to it.)
//! Equipped creature gets +1/+1.
//! Whenever equipped creature attacks, each opponent loses 1 life.
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{PHYREXIAN_GERM, living_weapon};

const EQUIPPED_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::Drossclaw
    .abilities(&[
        living_weapon(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&EQUIPPED_ATTACKS).effect(&lose_life(each_opponent(), 1)),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
