// Generated from the card store by `just card header`: notes go below the end marker.
//! Search for Tomorrow {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put it onto the battlefield, then shuffle.
//! Suspend 2—{G} (Rather than cast this card from your hand, you may pay {G} and exile it with two
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (unread bd0518324583, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearchForTomorrow
    .abilities(&[
        Ability::spell().effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefield,
        )),
        Ability::suspend(2, mana("{G}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
