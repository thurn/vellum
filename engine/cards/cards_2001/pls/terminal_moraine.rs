// Generated from the card store by `just card header`: notes go below the end marker.
//! Terminal Moraine
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}, Sacrifice this land: Search your library for a basic land card, put that card onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread f84bfca98a1e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerminalMoraine
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
