// Generated from the card store by `just card header`: notes go below the end marker.
//! Destroy the Evidence {4}{B}
//! Sorcery
//!
//! Destroy target land. Its controller reveals cards from the top of their library until they
//! reveal a land card, then puts those cards into their graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DestroyTheEvidence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            reveal_until_then(
                its_controller(),
                Filter::Types(Types::LAND),
                &Revealed {
                    found: PutTo::Graveyard,
                    rest: LibraryRest::Graveyard,
                    matches: 1,
                },
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Then]).refers(&[
        (0, Reference::It),
        (2, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
