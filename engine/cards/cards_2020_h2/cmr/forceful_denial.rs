// Generated from the card store by `just card header`: notes go below the end marker.
//! Forceful Denial {3}{U}{U}
//! Instant
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Counter target spell.
// End of the generated card header.
// Provisional (unread 10f4db3ffd90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForcefulDenial
    .abilities(&[
        Ability::cascade(),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
    ])
    .card();
