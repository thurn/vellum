// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinister Waltz {3}{B}{R}
//! Sorcery
//!
//! Choose three target creature cards in your graveyard. Return two of them at random to the
//! battlefield and put the other on the bottom of your library.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinisterWaltz
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            3,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
        ))
        .effect(&sequence(&[
            choose_random_up_to(target(), Amount::Fixed(2)),
            return_to_battlefield(those()),
            Effect::PutIntoLibrary {
                objects: target(),
                position: LibraryPosition::Bottom,
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
