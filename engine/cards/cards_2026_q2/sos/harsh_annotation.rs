// Generated from the card store by `just card header`: notes go below the end marker.
//! Harsh Annotation {1}{W}
//! Instant
//!
//! Destroy target creature. Its controller creates a 1/1 white and black Inkling creature token
//! with flying.
// End of the generated card header.
// Provisional (unread 8bd79671ca55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Harsh Annotation
static INKLING: CardDef = Token::InklingTokenWb11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::HarshAnnotation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(controller_of(nth_target(0)), &INKLING, 1),
        ]))])
    .card()
    .creating(&[&INKLING]);
