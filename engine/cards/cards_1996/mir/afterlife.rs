// Generated from the card store by `just card header`: notes go below the end marker.
//! Afterlife {2}{W}
//! Instant
//!
//! Destroy target creature. It can't be regenerated. Its controller creates a 1/1 white Spirit
//! creature token with flying.
// End of the generated card header.
// Provisional (unread ee97c7b51715, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Afterlife
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::Afterlife
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            create_tokens(controller_of(nth_target(0)), &SPIRIT, 1),
        ]))])
    .card()
    .creating(&[&SPIRIT]);
