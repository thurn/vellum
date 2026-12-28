// Generated from the card store by `just card header`: notes go below the end marker.
//! Germinate Recruits {2}{W}
//! Instant
//!
//! Create X 2/2 colorless Wizard Soldier creature tokens named Cadet, where X is the amount of life
//! you gained this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Germinate Recruits
static CADET: CardDef = Token::Cadet.card();

pub static CARD: CardDef = Printed::GerminateRecruits
    .abilities(&[Ability::spell().where_x().effect(&create_tokens_arriving(
        you(),
        &CADET,
        Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&CADET]);
