// Generated from the card store by `just card header`: notes go below the end marker.
//! Stroke of Midnight {2}{W}
//! Instant
//!
//! Destroy target nonland permanent. Its controller creates a 1/1 white Human creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stroke of Midnight
static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = Printed::StrokeOfMidnight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(controller_of(nth_target(0)), &HUMAN, 1),
        ]))])
    .card()
    .creating(&[&HUMAN]);
