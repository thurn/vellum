// Generated from the card store by `just card header`: notes go below the end marker.
//! The Hive {5}
//! Artifact
//!
//! {5}, {T}: Create a 1/1 colorless Insect artifact creature token with flying named Wasp. (It
//! can't be blocked except by creatures with flying or reach.)
// End of the generated card header.
// Provisional (unread ad29f9e1133e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Hive
static WASP: CardDef = Token::Wasp.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TheHive
    .abilities(
        &[
            Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&create_tokens(
                you(),
                &WASP,
                1,
            )),
        ],
    )
    .card()
    .creating(&[&WASP]);
