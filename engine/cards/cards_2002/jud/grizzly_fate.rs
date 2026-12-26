// Generated from the card store by `just card header`: notes go below the end marker.
//! Grizzly Fate {3}{G}{G}
//! Sorcery
//!
//! Create two 2/2 green Bear creature tokens.
//! Threshold — Create four 2/2 green Bear creature tokens instead if there are seven or more cards
//! in your graveyard.
//! Flashback {5}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 9c483be32c64, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Grizzly Fate
static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = Printed::GrizzlyFate
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        ),
        &create_tokens(you(), &BEAR, 4),
        &create_tokens(you(), &BEAR, 2),
    ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Threshold")])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{G}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&BEAR]);
