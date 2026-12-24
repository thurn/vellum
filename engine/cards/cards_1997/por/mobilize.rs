// Generated from the card store by `just card header`: notes go below the end marker.
//! Mobilize {G}
//! Sorcery
//!
//! Untap all creatures you control.
// End of the generated card header.
// Provisional (unread 6ea84d24855d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mobilize
    .abilities(&[
        Ability::spell().effect(&Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    ])
    .card();
