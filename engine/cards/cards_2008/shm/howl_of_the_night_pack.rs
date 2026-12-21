// Generated from the card store by `just card header`: notes go below the end marker.
//! Howl of the Night Pack {6}{G}
//! Sorcery
//!
//! Create a 2/2 green Wolf creature token for each Forest you control.
// End of the generated card header.
// Phase draft 0115cb0286c2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Howl of the Night Pack
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::HowlOfTheNightPack
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &WOLF,
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Whose(&Players::You),
        ]))),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&WOLF]);
