// Generated from the card store by `just card header`: notes go below the end marker.
//! Shefet Monitor {5}{G}
//! Creature — Lizard, 6/5
//!
//! Cycling {3}{G} ({3}{G}, Discard this card: Draw a card.)
//! When you cycle this card, you may search your library for a basic land card or a Desert card,
//! put it onto the battlefield, then shuffle. (Do this before you draw.)
// End of the generated card header.
// Provisional (unread 47ffd07c3445, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShefetMonitor
    .abilities(&[
        Ability::cycling(mana("{3}{G}")),
        Ability::when_cycled(&may(
            you(),
            &search(
                you(),
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Filter::Subtype(Subtype::Desert),
                ]),
                Found::OntoBattlefield,
            ),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
