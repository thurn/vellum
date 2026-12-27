// Generated from the card store by `just card header`: notes go below the end marker.
//! Telemin Performance {3}{U}{U}
//! Sorcery
//!
//! Target opponent reveals cards from the top of their library until they reveal a creature card.
//! That player puts all noncreature cards revealed this way into their graveyard, then you put the
//! creature card onto the battlefield under your control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::TeleminPerformance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&reveal_until_then(
            Players::Target(SpecIx::new(0)),
            creature(),
            &Revealed::new(
                PutTo::BattlefieldUnderYours { tapped: false },
                LibraryRest::Graveyard,
            ),
        ))])
    .card();
