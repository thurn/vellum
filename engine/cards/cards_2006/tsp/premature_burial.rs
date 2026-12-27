// Generated from the card store by `just card header`: notes go below the end marker.
//! Premature Burial {1}{B}
//! Sorcery
//!
//! Destroy target nonblack creature that entered since your last turn ended.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrematureBurial
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
                Filter::EnteredSinceYourLastTurnEnded,
            ]),
        ))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BURIAL: &str = Card::PrematureBurial;
    const BEARS: &str = Card::GrizzlyBears;
    const THOPTER: &str = Card::Ornithopter;

    /// Whether player 0 has a target for Premature Burial, and so can cast it.
    const fn can_bury(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: BURIAL,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature from the opponent's turn is destroyed, and none from your last")
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .hand(P0, &[THOPTER, BURIAL])
            .library(P0, &[Card::Swamp; 4])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .hand(P1, &[BEARS])
            .library(P1, &[Card::Forest; 4])
            .actions(&[
                ME.casts(THOPTER),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(BEARS),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                can_bury(true),
                // The Bears are the only legal target, so nobody is asked for one.
                ME.casts(BURIAL),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.controls(THOPTER, 1),
            ]),
        Scenario::new("a creature that entered before your last turn ended is no target")
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .hand(P0, &[THOPTER, BURIAL])
            .library(P0, &[Card::Swamp; 4])
            .library(P1, &[Card::Forest; 4])
            .actions(&[
                ME.casts(THOPTER),
                Resolve,
                can_bury(true),
                advance_to(3, TurnStep::PrecombatMain),
                can_bury(false),
            ]),
    ];
}
