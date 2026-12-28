// Generated from the card store by `just card header`: notes go below the end marker.
//! Neurok Familiar {1}{U}
//! Creature — Bird, 1/1
//!
//! Flying
//! When this creature enters, reveal the top card of your library. If it's an artifact card, put it
//! into your hand. Otherwise, put it into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeurokFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        reveal(top_of_library(&you(), 1)),
        if_else(
            Condition::Is(those(), Filter::Types(Types::ARTIFACT)),
            &return_to_hand(those()),
            &put_into_graveyard(those()),
        ),
    ]))])
    .card();
