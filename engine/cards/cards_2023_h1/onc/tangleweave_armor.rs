// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangleweave Armor {2}{G}{G}
//! Artifact — Equipment
//!
//! Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token,
//! then attach this to it.)
//! Equipped creature gets +X/+X, where X is the greatest mana value among your commanders.
//! Equip {4}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{PHYREXIAN_GERM, living_weapon};

const COMMANDER_MV: Amount = Amount::GreatestCommanderManaValue(Players::You);

pub static CARD: CardDef = Printed::TangleweaveArmor
    .abilities(&[
        living_weapon(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(&COMMANDER_MV, &COMMANDER_MV)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
