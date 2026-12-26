// Generated from the card store by `just card header`: notes go below the end marker.
//! Tergrid's Shadow {3}{B}{B}
//! Instant
//!
//! Each player sacrifices two creatures.
//! Foretell {2}{B}{B} (During your turn, you may pay {2} and exile this card from your hand face
//! down. Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TergridsShadow
    .abilities(&[
        Ability::spell().effect(&sacrifice_chosen(
            each_player(),
            Filter::Types(Types::CREATURE),
            2,
        )),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{2}{B}{B}"))])
    .card();
