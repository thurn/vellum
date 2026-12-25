// Generated from the card store by `just card header`: notes go below the end marker.
//! Drag the Canal {U}{B}
//! Instant
//!
//! Create a 2/2 white and blue Detective creature token. If a creature died this turn, you gain 2
//! life, surveil 2, then investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice
//! this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
static DETECTIVE: CardDef = Token::DetectiveToken.card();

pub static CARD: CardDef = Printed::DragTheCanal
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::Then])
        .effect(&sequence(&[
            create_tokens(you(), &DETECTIVE, 1),
            if_then(
                Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &sequence(&[gain_life(you(), 2), surveil(you(), 2), investigate()]),
            ),
        ]))])
    .card()
    .creating(&[&DETECTIVE, &crate::tokens::CLUE]);
