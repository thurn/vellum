// Generated from the card store by `just card header`: notes go below the end marker.
//! White Sun's Zenith {X}{W}{W}{W}
//! Instant
//!
//! Create X 2/2 white Cat creature tokens. Shuffle White Sun's Zenith into its owner's library.
// End of the generated card header.
// Provisional (unread ff4f83dffe77, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: White Sun's Zenith
static CAT: CardDef = Token::CatToken.card();

pub static CARD: CardDef = Printed::WhiteSunsZenith
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(you(), &CAT, Amount::X, Arrival::NONE),
        shuffle_into(Players::OwnerOf(this()), this()),
    ]))])
    .card()
    .creating(&[&CAT]);
