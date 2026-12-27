// Generated from the card store by `just card header`: notes go below the end marker.
//! Plow Under {3}{G}{G}
//! Sorcery
//!
//! Put two target lands on top of their owners' libraries.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlowUnder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&put_into_library(target(), LibraryPosition::TopOwnerOrder))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("the owner orders both lands on top")
        .battlefield(P0, &[Card::Forest; 5])
        .hand(P0, &[Card::PlowUnder])
        .battlefield(P1, &[Card::Island, Card::Plains])
        .library(P1, &[Card::Swamp])
        .actions(&[
            ME.casts(Card::PlowUnder),
            ME.targets(Card::Island),
            ME.targets(Card::Plains),
            Resolve,
            THEM.picks(Card::Island),
            advance_to(1, TurnStep::PrecombatMain),
            THEM.library_top(&[Card::Island, Card::Plains, Card::Swamp]),
        ])];
}
