// Generated from the card store by `just card header`: notes go below the end marker.
//! Gather the White Lotus {4}{W}
//! Sorcery
//!
//! Create a 1/1 white Ally creature token for each Plains you control. Scry 2. (Look at the top two
//! cards of your library, then put any number of them on the bottom and the rest on top in any
//! order.)
// End of the generated card header.
// Phase draft 9c48269dc79b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Gather the White Lotus
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::GatherTheWhiteLotus
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(
            you(),
            &ALLY,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Whose(&Players::You),
            ]))),
            Arrival::NONE,
        ),
        scry(you(), 2),
    ]))])
    .card()
    .creating(&[&ALLY]);
