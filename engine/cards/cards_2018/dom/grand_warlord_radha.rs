// Generated from the card store by `just card header`: notes go below the end marker.
//! Grand Warlord Radha {2}{R}{G}
//! Legendary Creature — Elf Warrior, 3/4
//!
//! Haste
//! Whenever one or more creatures you control attack, add that much mana in any combination of {R}
//! and/or {G}. Until end of turn, you don't lose this mana as steps and phases end.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrandWarlordRadha
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::ANY,
    ))
    .effect(&add_kept_mana_in_colors(
        you(),
        Amount::Carried,
        Colors::RED.union(Colors::GREEN),
        Duration::EndOfTurn,
    ))])
    .card();
