// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenzied Tilling {3}{R}{G}
//! Sorcery
//!
//! Destroy target land. Search your library for a basic land card, put that card onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 32587269bda6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrenziedTilling
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
