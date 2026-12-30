// Generated from the card store by `just card header`: notes go below the end marker.
//! Sweep the Skies {X}{U}{U}
//! Sorcery
//!
//! Converge — Create a 1/1 colorless Thopter artifact creature token with flying for each color of
//! mana spent to cast this spell.
// End of the generated card header.
// Provisional (unread 6ebeee2dc003, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sweep the Skies
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SweepTheSkies
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &THOPTER,
        Amount::Paid(PaidAmount::ColorsSpent),
        Arrival::NONE,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card()
    .creating(&[&THOPTER]);
