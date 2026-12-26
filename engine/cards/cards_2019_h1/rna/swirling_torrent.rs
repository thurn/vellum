// Generated from the card store by `just card header`: notes go below the end marker.
//! Swirling Torrent {5}{U}
//! Sorcery
//!
//! Choose one or both —
//! • Put target creature on top of its owner's library.
//! • Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwirlingTorrent
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &put_into_library(target(), LibraryPosition::Top),
                &[TargetSpec::creature()],
            ),
            Mode::new(&return_to_hand(target()), &[TargetSpec::creature()]),
        ],
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
