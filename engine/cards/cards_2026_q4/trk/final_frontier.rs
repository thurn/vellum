// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Frontier {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card or Planet card, put it onto the battlefield tapped,
//! then shuffle.
//! Beam me up {1}{G} (You may cast this card from your graveyard for {1}{G} if you also return a
//! creature you control to its owner's hand. Then exile this spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalFrontier
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Filter::Subtype(Subtype::Planet),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::beam_me_up(mana("{1}{G}"))])
    .card();
