// Generated from the card store by `just card header`: notes go below the end marker.
//! Bifurcate {3}{G}
//! Sorcery
//!
//! Search your library for a permanent card with the same name as target nontoken creature, put
//! that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread e01bd431e02f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bifurcate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
        ))
        .effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::SameNameAs(&target()),
            ]),
            Found::ThatCardOntoBattlefield,
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
