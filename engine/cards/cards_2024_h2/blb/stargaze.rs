// Generated from the card store by `just card header`: notes go below the end marker.
//! Stargaze {X}{B}{B}
//! Sorcery
//!
//! Look at twice X cards from the top of your library. Put X cards from among them into your hand
//! and the rest into your graveyard. You lose X life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stargaze
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Times(2, &Amount::X),
            take: Taken::IntoHand(&Amount::X),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        },
        Effect::LoseLife {
            player: you(),
            amount: Amount::X,
        },
    ]))])
    .card();
