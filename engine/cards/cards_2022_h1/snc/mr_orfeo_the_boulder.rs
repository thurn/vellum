// Generated from the card store by `just card header`: notes go below the end marker.
//! Mr. Orfeo, the Boulder {1}{B}{R}{G}
//! Legendary Creature — Rhino Warrior, 2/4
//!
//! Whenever you attack, double target creature's power until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MrOrfeoTheBoulder
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::ANY,
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::MultiplyPt {
            factor: 2,
            power: true,
            toughness: false,
        }],
        Duration::EndOfTurn,
    ))])
    .card();
