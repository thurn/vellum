// Generated from the card store by `just card header`: notes go below the end marker.
//! The Final Days {2}{B}{B}
//! Sorcery
//!
//! Create two tapped 2/2 black Horror creature tokens. If this spell was cast from a graveyard,
//! instead create X of those tokens, where X is the number of creature cards in your graveyard.
//! Flashback {4}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HORROR: CardDef = Token::HorrorToken.card();
static CREATURE_CARDS: Amount =
    Amount::Count(&cards_in(Zone::Graveyard, &Players::You, creature()));

pub static CARD: CardDef = Printed::TheFinalDays
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{B}{B}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::CastFrom(Objects::This, Zone::Graveyard),
        &create_tokens_arriving(you(), &HORROR, CREATURE_CARDS, Arrival::TAPPED),
        &create_tapped_tokens(you(), &HORROR, 2),
    ))])
    .card()
    .creating(&[&HORROR]);
