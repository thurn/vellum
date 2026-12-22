// Generated from the card store by `just card header`: notes go below the end marker.
//! Excavation Explosion {2}{R}
//! Sorcery
//!
//! Excavation Explosion deals 3 damage to any target. Create a tapped Powerstone token. (It's an
//! artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Phase draft 5ed895c81219: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::ExcavationExplosion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            create_tapped_tokens(you(), &POWERSTONE, 1),
        ]))])
    .card()
    .creating(&[&POWERSTONE]);
