// Generated from the card store by `just card header`: notes go below the end marker.
//! Devout Decree {1}{W}
//! Sorcery
//!
//! Exile target creature or planeswalker that's black or red. Scry 1. (Look at the top card of your
//! library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevoutDecree
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            Filter::Colors(Colors::BLACK.union(Colors::RED)),
        ])))
        .effect(&sequence(&[exile(target()), scry(you(), 1)]))])
    .card();
