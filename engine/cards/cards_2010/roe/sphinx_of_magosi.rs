// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of Magosi {3}{U}{U}{U}
//! Creature — Sphinx, 6/6
//!
//! Flying
//! {2}{U}: Draw a card, then put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 2d1bfc4dc3f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfMagosi
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&sequence(&[
            draw(you(), 1),
            add_counters(this(), CounterKind::PlusOne, 1),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
