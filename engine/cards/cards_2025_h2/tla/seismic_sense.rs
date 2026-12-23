// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Sense {G}
//! Sorcery — Lesson
//!
//! Look at the top X cards of your library, where X is the number of lands you control. You may
//! reveal a creature or land card from among them and put it into your hand. Put the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::SeismicSense
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Count(&LANDS),
        take: Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ]))),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Random),
    })])
    .card();
