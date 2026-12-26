// Generated from the card store by `just card header`: notes go below the end marker.
//! Everdream {1}{U}
//! Instant
//!
//! Draw a card.
//! Splice onto instant or sorcery {2}{U} (As you cast an instant or sorcery spell, you may reveal
//! this card from your hand and pay its splice cost. If you do, add this card's effects to that
//! spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Everdream
    .abilities(&[
        Ability::spell().effect(&draw(you(), 1)),
        Ability::splice_onto(
            &Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            mana("{2}{U}"),
        ),
    ])
    .card();
