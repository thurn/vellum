// Generated from the card store by `just card header`: notes go below the end marker.
//! Vizier of the Anointed {3}{U}
//! Creature — Human Cleric, 2/4
//!
//! When this creature enters, you may search your library for a creature card with eternalize or
//! embalm, put that card into your graveyard, then shuffle.
//! Whenever you activate an eternalize or embalm ability, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VizierOfTheAnointed
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    creature(),
                    Filter::AnyOf(&[Filter::HasEternalize, Filter::HasEmbalm]),
                ]),
                Found::IntoGraveyard,
            ),
        )),
        Ability::triggered(&Trigger::activates_eternalize_or_embalm(Players::You))
            .effect(&draw(you(), 1)),
    ])
    .card();
