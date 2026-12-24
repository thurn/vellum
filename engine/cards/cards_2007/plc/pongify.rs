// Generated from the card store by `just card header`: notes go below the end marker.
//! Pongify {U}
//! Instant
//!
//! Destroy target creature. It can't be regenerated. Its controller creates a 3/3 green Ape
//! creature token.
// End of the generated card header.
// Provisional (unread cd1bfed8cdf1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pongify
static APE: CardDef = Token::ApeToken.card();

pub static CARD: CardDef = Printed::Pongify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            create_tokens(controller_of(nth_target(0)), &APE, 1),
        ]))])
    .card()
    .creating(&[&APE]);
