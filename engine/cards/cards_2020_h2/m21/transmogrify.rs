// Generated from the card store by `just card header`: notes go below the end marker.
//! Transmogrify {3}{R}
//! Sorcery
//!
//! Exile target creature. That creature's controller reveals cards from the top of their library
//! until they reveal a creature card. That player puts that card onto the battlefield, then
//! shuffles the rest into their library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::Transmogrify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            reveal_until_then(
                controller_of(target()),
                creature(),
                &Revealed::new(PutTo::Battlefield { tapped: false }, LibraryRest::Shuffled),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop, Join::Then])
        .refers(&[
            (0, Reference::That(ReferenceNoun::Creature)),
            (2, Reference::That(ReferenceNoun::Card)),
        ])])
    .card();
