// Generated from the card store by `just card header`: notes go below the end marker.
//! Eradicate {2}{B}{B}
//! Sorcery
//!
//! Exile target nonblack creature. Search its controller's graveyard, hand, and library for all
//! cards with the same name as that creature and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED: Objects = those();

pub static CARD: CardDef = Printed::Eradicate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ])))
        .effect(&sequence(&[
            exile(target()),
            search_zones(
                you(),
                &Players::ControllerOf(EXILED),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::SameNameAs(&EXILED),
                Found::ExileAll,
            ),
        ]))])
    .card();
