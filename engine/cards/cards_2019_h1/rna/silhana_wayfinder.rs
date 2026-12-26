// Generated from the card store by `just card header`: notes go below the end marker.
//! Silhana Wayfinder {1}{G}
//! Creature — Elf Scout, 2/1
//!
//! When this creature enters, look at the top four cards of your library. You may reveal a creature
//! or land card from among them and put it on top of your library. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TOP_FOUR: Objects = top_of_library(&Players::You, 4);
static CREATURE_OR_LAND: Filter =
    Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]);

pub static CARD: CardDef = Printed::SilhanaWayfinder
    .abilities(&[when_enters(&sequence(&[
        look_at(you(), top_of_library(&Players::You, 4)),
        may_choose(
            you(),
            Objects::Matching(&TOP_FOUR, CREATURE_OR_LAND),
            Prompt::new(Purpose::Choose).most(1),
        ),
        Effect::Reveal(those()),
        Effect::PutIntoLibrary {
            objects: those(),
            position: LibraryPosition::Top,
        },
        Effect::PutIntoLibrary {
            objects: Objects::ExceptThose(&TOP_FOUR),
            position: LibraryPosition::BottomRandom,
        },
    ]))])
    .card();
