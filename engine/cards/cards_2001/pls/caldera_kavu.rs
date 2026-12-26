// Generated from the card store by `just card header`: notes go below the end marker.
//! Caldera Kavu {2}{R}
//! Creature — Kavu, 2/2
//!
//! {1}{B}: This creature gets +1/+1 until end of turn.
//! {G}: This creature becomes the color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread c629439701fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalderaKavu
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::Color,
                set: true,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .card();
