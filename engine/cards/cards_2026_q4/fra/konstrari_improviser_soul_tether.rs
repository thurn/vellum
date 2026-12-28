// Generated from the card store by `just card header`: notes go below the end marker.
//! Konstrari Improviser {1}{R/G}
//! Creature — Human Artificer, 2/2
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Soul Tether {2}{R/G}
//! Sorcery
//!
//! Create a Heartwood token. (It's a red and green artifact with "{T}: Add {R} or {G}.")
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::HEARTWOOD;

pub static CARD: CardDef = card_with_shape(
    Card::KonstrariImproviserSoulTether,
    PrintedShape::KonstrariImproviser,
    &[
        Printed::KonstrariImproviser
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::SoulTether.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &HEARTWOOD,
            1,
        ))]),
    ],
)
.creating(&[&HEARTWOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::KonstrariImproviserSoulTether;
    const IMP: &str = "Konstrari Improviser";
    const TETHER: &str = "Soul Tether";
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Konstrari Improviser casts Soul Tether for a Heartwood token")
        .hand(P0, &[SELF])
        .battlefield(P0, &[FOREST; 5])
        .actions(&[
            ME.casts(IMP),
            Resolve,
            ME.has(Zone::Exile, TETHER, 1),
            ME.casts_face(TETHER, FaceIx::BACK),
            Resolve,
            ME.has(Zone::Exile, TETHER, 0),
            ME.controls("Heartwood Token", 1),
        ])];
}
