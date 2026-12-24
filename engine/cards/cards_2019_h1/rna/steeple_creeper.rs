// Generated from the card store by `just card header`: notes go below the end marker.
//! Steeple Creeper {2}{G}
//! Creature — Frog Snake, 4/2
//!
//! {3}{U}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 82e241f75bff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteepleCreeper
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
