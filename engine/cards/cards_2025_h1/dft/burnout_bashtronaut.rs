// Generated from the card store by `just card header`: notes go below the end marker.
//! Burnout Bashtronaut {R}
//! Creature — Goblin Warrior, 1/1
//!
//! Menace
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! {2}: This creature gets +1/+0 until end of turn.
//! Max speed — This creature has double strike.
// End of the generated card header.
// Phase draft a38762c44ad2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurnoutBashtronaut
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::start_your_engines(),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::max_speed(Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        })),
    ])
    .card();
