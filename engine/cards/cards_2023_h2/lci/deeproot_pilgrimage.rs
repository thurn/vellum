// Generated from the card store by `just card header`: notes go below the end marker.
//! Deeproot Pilgrimage {1}{U}
//! Enchantment
//!
//! Whenever one or more nontoken Merfolk you control become tapped, create a 1/1 blue Merfolk
//! creature token with hexproof.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Nontoken Merfolk you control".
const NONTOKEN_MERFOLK: Filter =
    Filter::All(&[Filter::Subtype(Subtype::Merfolk), nontoken(), yours()]);

static MERFOLK: CardDef = Token::MerfolkToken.keywords(Keywords::HEXPROOF).card();

pub static CARD: CardDef = Printed::DeeprootPilgrimage
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_tapped(vellum_card::Subject::A(NONTOKEN_MERFOLK)).batched() },
    )
    .effect(&create_tokens(you(), &MERFOLK, 1))])
    .card()
    .creating(&[&MERFOLK]);
