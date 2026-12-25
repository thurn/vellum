// Generated from the card store by `just card header`: notes go below the end marker.
//! Portcullis Vine {G}
//! Creature — Plant Wall, 0/3
//!
//! Defender (This creature can't attack.)
//! {2}, {T}, Sacrifice a creature with defender: Draw a card.
// End of the generated card header.
// Provisional (unread 68df7b44106b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PortcullisVine
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::DEFENDER),
            ])),
        ],
    ))
    .effect(&draw(you(), 1))])
    .card();
