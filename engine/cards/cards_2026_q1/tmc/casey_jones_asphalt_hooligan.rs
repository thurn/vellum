// Generated from the card store by `just card header`: notes go below the end marker.
//! Casey Jones, Asphalt Hooligan {2}{R}
//! Legendary Creature — Human Berserker, 2/2
//!
//! Double strike (This creature deals both first-strike and regular combat damage.)
//! {4}: Double Casey Jones's power until end of turn. Any player may activate this ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::CaseyJonesAsphaltHooligan
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{4}")))
        .effect(&modify(
            this(),
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: false,
            }],
            Duration::EndOfTurn,
        ))
        .any_player()])
    .card();
