// Generated from the card store by `just card header`: notes go below the end marker.
//! Howl of the Night Pack {6}{G}
//! Sorcery
//!
//! Create a 2/2 green Wolf creature token for each Forest you control.
// End of the generated card header.
// Provisional (unread 0115cb0286c2, rulings, ui): `just set debt` says what is left to settle.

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
