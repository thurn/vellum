// Generated from the card store by `just card header`: notes go below the end marker.
//! Specter of the Fens {3}{B}
//! Creature — Specter, 2/3
//!
//! Flying
//! {5}{B}: Target opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread 740c53e47816, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpecterOfTheFens
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{B}")))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
        ]))])
    .card();
