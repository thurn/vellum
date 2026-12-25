// Generated from the card store by `just card header`: notes go below the end marker.
//! Slime Molding {X}{G}
//! Sorcery
//!
//! Create an X/X green Ooze creature token.
// End of the generated card header.
// Provisional (unread a47ca29e4d4d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Slime Molding
use vellum_card::SizedTokens;
static OOZE: CardDef = Token::OozeToken.abilities(&[Ability::sized_by_x()]).card();
static SIZED_OOZE: SizedTokens = SizedTokens {
    player: you(),
    token: &OOZE,
    count: Amount::Fixed(1),
    size: Amount::X,
};

pub static CARD: CardDef = Printed::SlimeMolding
    .abilities(&[Ability::spell().effect(&Effect::CreateSizedTokens(&SIZED_OOZE))])
    .card()
    .creating(&[&OOZE]);
