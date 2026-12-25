// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Lotus {0}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Add three mana of any one color.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackLotus
    .abilities(&[Ability::mana(tap_and_sacrifice(), ManaSet::any_color(3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LOTUS: &str = Card::BlackLotus;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it costs no mana and pays for a spell that costs three")
                .hand(P0, &[LOTUS, Prop::Flier])
                .actions(&[
                    ME.casts(LOTUS),
                    Resolve,
                    ME.controls(LOTUS, 1),
                    ME.casts(Prop::Flier),
                    Resolve,
                    ME.controls(Prop::Flier, 1),
                    ME.controls(LOTUS, 0),
                    ME.has(Zone::Graveyard, LOTUS, 1),
                ]),
        ];
}
