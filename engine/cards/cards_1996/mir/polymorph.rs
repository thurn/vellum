// Generated from the card store by `just card header`: notes go below the end marker.
//! Polymorph {3}{U}
//! Sorcery
//!
//! Destroy target creature. It can't be regenerated. Its controller reveals cards from the top of
//! their library until they reveal a creature card. The player puts that card onto the battlefield,
//! then shuffles all other cards revealed this way into their library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Polymorph
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            reveal_until_then(
                its_controller(),
                Filter::Types(Types::CREATURE),
                &Revealed {
                    found: PutTo::Battlefield { tapped: false },
                    rest: LibraryRest::Shuffled,
                    matches: 1,
                },
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop, Join::Then])
        .refers(&[
            (0, Reference::It),
            (3, Reference::That(ReferenceNoun::Card)),
        ])])
    .card();
