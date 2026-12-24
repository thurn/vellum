// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Procession {2/W}{2/W}{2/W}
//! Sorcery
//!
//! Create three 1/1 white Spirit creature tokens with flying.
// End of the generated card header.
// Provisional (unread 56cc6048744a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spectral Procession
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SpectralProcession
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SPIRIT, 3))])
    .card()
    .creating(&[&SPIRIT]);
