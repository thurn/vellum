// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum of Fruitful Harvest {2}{G}
//! Legendary Enchantment — Shrine
//!
//! At the beginning of your first main phase, add X mana of any one color, where X is the number of
//! Shrines you control.
// End of the generated card header.
// Phase draft 0fa26f87b9df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctumOfFruitfulHarvest
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .where_x()
            .effect(&add_mana_of_one_color(
                you(),
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Shrine),
                    Filter::Whose(&Players::You),
                ]))),
            )),
    ])
    .card();
