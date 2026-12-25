// Generated from the card store by `just card header`: notes go below the end marker.
//! Nurturing Bristleback {5}{G}{G}
//! Creature — Dinosaur, 5/5
//!
//! When this creature enters, create a 3/3 green Dinosaur creature token.
//! Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 2fbc0c3451dd, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nurturing Bristleback
static DINOSAUR: CardDef = Token::DinosaurTokenG.card();

pub static CARD: CardDef = Printed::NurturingBristleback
    .abilities(&[
        when_enters(&create_tokens(you(), &DINOSAUR, 1)),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Forest)),
        ),
    ])
    .card()
    .creating(&[&DINOSAUR]);
