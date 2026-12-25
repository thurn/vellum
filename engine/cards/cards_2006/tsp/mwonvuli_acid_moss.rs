// Generated from the card store by `just card header`: notes go below the end marker.
//! Mwonvuli Acid-Moss {2}{G}{G}
//! Sorcery
//!
//! Destroy target land. Search your library for a Forest card, put that card onto the battlefield
//! tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 9589b65e62cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MwonvuliAcidMoss
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            search(
                you(),
                Filter::Subtype(Subtype::Forest),
                Found::OntoBattlefieldTapped,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
