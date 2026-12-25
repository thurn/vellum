// Generated from the card store by `just card header`: notes go below the end marker.
//! Xerex Strobe-Knight {2}{U}
//! Creature — Human Knight, 2/2
//!
//! Flying, vigilance
//! {T}: Create a 2/2 white and blue Knight creature token with vigilance. Activate only if you've
//! cast two or more spells this turn.
// End of the generated card header.
// Provisional (unread 8539434b3a7d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Xerex Strobe-Knight
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::XerexStrobeKnight
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&create_tokens(you(), &KNIGHT, 1))])
    .card()
    .creating(&[&KNIGHT]);
