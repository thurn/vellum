// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Falling {3}{U}{U}
//! Enchantment Creature — Nightmare, 4/4
//!
//! Flying
//! Whenever this creature attacks, target creature defending player controls gets -2/-0 and loses
//! flying until your next turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearOfFalling
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&modify(
        target(),
        &[
            Modification::ModifyPt(-2, 0),
            Modification::LoseKeywords(Keywords::FLYING),
        ],
        Duration::UntilYourNextTurn,
    ))
    .target(&TargetSpec::creature().that_player_controls())])
    .card();
