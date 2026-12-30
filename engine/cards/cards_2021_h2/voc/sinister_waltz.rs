// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinister Waltz {3}{B}{R}
//! Sorcery
//!
//! Choose three target creature cards in your graveyard. Return two of them at random to the
//! battlefield and put the other on the bottom of your library.
// End of the generated card header.

use crate::prelude::*;

const THEM: Objects = target();

pub static CARD: CardDef = Printed::SinisterWaltz
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            3,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
        ))
        .effect(&sequence(&[
            choose_random_up_to(target(), Amount::Fixed(2)),
            // The one not chosen goes to the bottom first, so that the two chosen are told
            // from it even when they can't enter.
            Effect::PutIntoLibrary {
                objects: Objects::ExceptThose(&THEM),
                position: LibraryPosition::Bottom,
            },
            return_to_battlefield(Objects::ExceptThose(&THEM)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
