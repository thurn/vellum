// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep Reconnaissance {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put that card onto the battlefield tapped, then
//! shuffle.
//! Flashback {4}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 4dec3bfed002, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepReconnaissance
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{G}"),
        parts: &[],
    }])
    .card();
