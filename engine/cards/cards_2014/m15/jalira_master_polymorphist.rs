// Generated from the card store by `just card header`: notes go below the end marker.
//! Jalira, Master Polymorphist {3}{U}
//! Legendary Creature — Human Wizard, 2/2
//!
//! {2}{U}, {T}, Sacrifice another creature: Reveal cards from the top of your library until you
//! reveal a nonlegendary creature card. Put that card onto the battlefield and the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (unread dc3e0fded751, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaliraMasterPolymorphist
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{U}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ],
    ))
    .effect(&reveal_until_then(
        you(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
        ]),
        &Revealed {
            found: PutTo::Battlefield { tapped: false },
            rest: LibraryRest::Bottom(LibraryOrder::Random),
            matches: 1,
        },
    ))])
    .card();
