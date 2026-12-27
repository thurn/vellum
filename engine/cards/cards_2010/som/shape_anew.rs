// Generated from the card store by `just card header`: notes go below the end marker.
//! Shape Anew {3}{U}
//! Sorcery
//!
//! The controller of target artifact sacrifices it, then reveals cards from the top of their
//! library until they reveal an artifact card. That player puts that card onto the battlefield,
//! then shuffles all other cards revealed this way into their library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShapeAnew
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)))
        .effect(&sequence(&[
            sacrifice(target()),
            reveal_until_then(
                controller_of(target()),
                Filter::Types(Types::ARTIFACT),
                &Revealed::new(PutTo::Battlefield { tapped: false }, LibraryRest::Shuffled),
            ),
        ]))])
    .card();
