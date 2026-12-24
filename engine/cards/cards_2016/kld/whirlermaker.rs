// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlermaker {3}
//! Artifact
//!
//! {4}, {T}: Create a 1/1 colorless Thopter artifact creature token with flying.
// End of the generated card header.
// Provisional (unread f8bdba071f4d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Whirlermaker
static THOPTER: CardDef = Token::ThopterTokenC.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::Whirlermaker
    .abilities(
        &[
            Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&create_tokens(
                you(),
                &THOPTER,
                1,
            )),
        ],
    )
    .card()
    .creating(&[&THOPTER]);
