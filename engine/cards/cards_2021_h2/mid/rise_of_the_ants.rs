// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise of the Ants {4}{G}{G}
//! Sorcery
//!
//! Create two 3/3 green Insect creature tokens. You gain 2 life.
//! Flashback {6}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft 0858ffe9493b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Rise of the Ants
static INSECT: CardDef = Token::InsectTokenG33.card();

pub static CARD: CardDef = Printed::RiseOfTheAnts
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &INSECT, 2),
        gain_life(you(), 2),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{G}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&INSECT]);
