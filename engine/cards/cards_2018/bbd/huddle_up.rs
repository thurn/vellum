// Generated from the card store by `just card header`: notes go below the end marker.
//! Huddle Up {2}{U}
//! Sorcery
//!
//! Assist (Another player can pay up to {2} of this spell's cost.)
//! Two target players each draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuddleUp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(2, TargetKind::Player, Filter::Any))
        .effect(&draw(target_player(), 1))])
    .casting(&[CastingOption::Assist])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HUDDLE: &str = Card::HuddleUp;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("another player pays for Huddle Up, and each of two players draws")
                .hand(P0, &[HUDDLE])
                .library(P0, &[ISLAND; 2])
                .library(P1, &[ISLAND; 2])
                .battlefield(P0, &[ISLAND])
                .battlefield(P1, &[ISLAND, ISLAND])
                .actions(&[
                    ME.casts(HUDDLE),
                    ME.targets_player(ME),
                    THEM.chooses_number(2),
                    Resolve,
                    ME.has_cards(Zone::Hand, 1),
                    THEM.has_cards(Zone::Hand, 1),
                ]),
        ];
}
