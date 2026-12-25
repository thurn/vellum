// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Tusker {5}{G}{G}
//! Creature — Boar Beast, 6/5
//!
//! Cycling {2}{G} ({2}{G}, Discard this card: Draw a card.)
//! When you cycle this card, you may search your library for a basic land card, reveal that card,
//! put it into your hand, then shuffle. (Do this before you draw.)
// End of the generated card header.
// Provisional (unread 72de60c1144e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanTusker
    .abilities(&[
        Ability::cycling(mana("{2}{G}")),
        Ability::when_cycled(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
