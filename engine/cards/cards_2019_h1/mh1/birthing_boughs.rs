// Generated from the card store by `just card header`: notes go below the end marker.
//! Birthing Boughs {3}
//! Artifact
//!
//! {4}, {T}: Create a 2/2 colorless Shapeshifter creature token with changeling. (It is every
//! creature type.)
// End of the generated card header.
// Provisional (unread dccf88189e20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Birthing Boughs
static SHAPESHIFTER: CardDef = Token::ShapeshifterToken
    .keywords(Keywords::CHANGELING)
    .card();

pub static CARD: CardDef = Printed::BirthingBoughs
    .abilities(
        &[
            Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&create_tokens(
                you(),
                &SHAPESHIFTER,
                1,
            )),
        ],
    )
    .card()
    .creating(&[&SHAPESHIFTER]);
