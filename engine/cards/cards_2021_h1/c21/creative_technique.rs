// Generated from the card store by `just card header`: notes go below the end marker.
//! Creative Technique {4}{R}
//! Sorcery
//!
//! Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also
//! copy it.)
//! Shuffle your library, then reveal cards from the top of it until you reveal a nonland card.
//! Exile that card and put the rest on the bottom of your library in a random order. You may cast
//! the exiled card without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILE_THE_NONLAND: Revealed =
    Revealed::new(PutTo::Exile, LibraryRest::Bottom(LibraryOrder::Random));

pub static CARD: CardDef = Printed::CreativeTechnique
    .abilities(&[
        Ability::DEMONSTRATE,
        Ability::spell().effect(&sequence(&[
            shuffle(you()),
            reveal_until_then(you(), nonland(), &EXILE_THE_NONLAND),
            may_cast_free(you(), Objects::LastOfThose),
        ])),
    ])
    .card();
