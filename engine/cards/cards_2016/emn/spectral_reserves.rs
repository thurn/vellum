// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Reserves {3}{W}
//! Sorcery
//!
//! Create two 1/1 white Spirit creature tokens with flying. You gain 2 life.
// End of the generated card header.
// Provisional (unread 5cdf9c61157c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spectral Reserves
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SpectralReserves
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &SPIRIT, 2),
        gain_life(you(), 2),
    ]))])
    .card()
    .creating(&[&SPIRIT]);
