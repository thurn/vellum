// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Fell Beast {4}{B}{B}
//! Creature — Drake Beast, 4/4
//!
//! Flying
//! When this creature enters, each opponent sacrifices a creature of their choice. Create a Food
//! token for each creature sacrificed this way. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::VoraciousFellBeast
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        sacrifice_chosen(each_opponent(), Filter::Types(Types::CREATURE), 1),
        create_tokens_arriving(
            you(),
            &FOOD,
            Amount::SacrificedMatching(&Filter::Types(Types::CREATURE)),
            Arrival::NONE,
        ),
    ]))])
    .card()
    .creating(&[&FOOD]);
