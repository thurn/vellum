// Generated from the card store by `just card header`: notes go below the end marker.
//! Generous Gift {2}{W}
//! Instant
//!
//! Destroy target permanent. Its controller creates a 3/3 green Elephant creature token.
// End of the generated card header.
// Provisional (unread 221fee7d2920, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Generous Gift
static ELEPHANT: CardDef = Token::ElephantToken.card();

pub static CARD: CardDef = Printed::GenerousGift
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(controller_of(nth_target(0)), &ELEPHANT, 1),
        ]))])
    .card()
    .creating(&[&ELEPHANT]);
