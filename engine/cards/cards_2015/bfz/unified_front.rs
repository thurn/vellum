// Generated from the card store by `just card header`: notes go below the end marker.
//! Unified Front {3}{W}
//! Sorcery
//!
//! Converge — Create a 1/1 white Kor Ally creature token for each color of mana spent to cast this
//! spell.
// End of the generated card header.
// Provisional (unread 3cbb240c36be, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Unified Front
static KOR_ALLY: CardDef = Token::KorAllyToken.card();

pub static CARD: CardDef = Printed::UnifiedFront
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &KOR_ALLY,
        Amount::Paid(PaidAmount::ColorsSpent),
        Arrival::NONE,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card()
    .creating(&[&KOR_ALLY]);
