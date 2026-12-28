// Generated from the card store by `just card header`: notes go below the end marker.
//! Proteus Staff {3}
//! Artifact
//!
//! {2}{U}, {T}: Put target creature on the bottom of its owner's library. That creature's
//! controller reveals cards from the top of their library until they reveal a creature card. The
//! player puts that card onto the battlefield and the rest on the bottom of their library in any
//! order. Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProteusStaff
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                put_into_library(target(), LibraryPosition::Bottom),
                reveal_until_then(
                    its_controller(),
                    Filter::Types(Types::CREATURE),
                    &Revealed {
                        found: PutTo::Battlefield { tapped: false },
                        rest: LibraryRest::Bottom(LibraryOrder::Any),
                        matches: 1,
                    },
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
        (3, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
