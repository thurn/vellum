// Generated from the card store by `just card header`: notes go below the end marker.
//! Jennika, Bad Apple Big Sister {4}{W}
//! Legendary Creature — Mutant Ninja Turtle, 3/3
//!
//! When Jennika enters, create a 2/2 red Mutant creature token.
//! Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 7596bc98f6ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Jennika, Bad Apple Big Sister
static MUTANT: CardDef = Token::MutantToken.card();

pub static CARD: CardDef = Printed::JennikaBadAppleBigSister
    .abilities(&[
        when_enters(&create_tokens(you(), &MUTANT, 1)),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Plains)),
        ),
    ])
    .card()
    .creating(&[&MUTANT]);
