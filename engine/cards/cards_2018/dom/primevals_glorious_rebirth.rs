// Generated from the card store by `just card header`: notes go below the end marker.
//! Primevals' Glorious Rebirth {5}{W}{B}
//! Legendary Sorcery
//!
//! (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
//! Return all legendary permanent cards from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimevalsGloriousRebirth
    .abilities(&[
        Ability::spell().effect(&put_onto_battlefield(&onto_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        )))),
    ])
    .card();
