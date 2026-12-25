// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Herd {8}{W}{W}
//! Sorcery
//!
//! Create X 1/1 white Pegasus creature tokens with flying, where X is your life total.
// End of the generated card header.
// Provisional (unread 6066e0aa9a67, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Storm Herd
static PEGASUS: CardDef = Token::PegasusToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::StormHerd
    .abilities(&[Ability::spell().where_x().effect(&create_tokens_arriving(
        you(),
        &PEGASUS,
        Amount::Life(Players::You),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&PEGASUS]);
