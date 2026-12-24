// Generated from the card store by `just card header`: notes go below the end marker.
//! Beast Within {2}{G}
//! Instant
//!
//! Destroy target permanent. Its controller creates a 3/3 green Beast creature token.
// End of the generated card header.
// Provisional (unread 25705a467920, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Beast Within
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::BeastWithin
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(controller_of(nth_target(0)), &BEAST, 1),
        ]))])
    .card()
    .creating(&[&BEAST]);
