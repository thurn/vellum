// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Dryad {1}{G}{G}
//! Creature — Dryad, 2/1
//!
//! Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
//! When this creature enters, you may search your library for a Forest card, put it onto the
//! battlefield tapped under target player's control, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PutOnto, SpecIx};

const TAPPED_FOR_THEM: PutOnto = PutOnto {
    tapped: true,
    ..onto_battlefield_under(those(), Players::Target(SpecIx::new(0)))
};

pub static CARD: CardDef = Printed::YavimayaDryad
    .keywords(Keywords::FORESTWALK)
    .abilities(&[when_enters(&may(
        you(),
        &sequence(&[
            search(
                you(),
                Filter::Subtype(Subtype::Forest),
                Found::KeepWithoutShuffle,
            ),
            put_onto_battlefield(&TAPPED_FOR_THEM),
            shuffle(you()),
        ]),
    ))
    .target(&TargetSpec::player())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
