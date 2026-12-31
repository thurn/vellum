// Generated from the card store by `just card header`: notes go below the end marker.
//! Frost Breath {2}{U}
//! Instant
//!
//! Tap up to two target creatures. Those creatures don't untap during their controller's next untap
//! step.
// End of the generated card header.

use crate::prelude::*;

// "Those creatures" are the targets, tapped or not: a target that was tapped already stays
// tapped and still skips its controller's next untap step (the card's ruling).
pub static CARD: CardDef = Printed::FrostBreath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Frost Breath taps two creatures")
        .interaction(&[Card::SerraAngel])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
        .hand(P0, &[Card::FrostBreath])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::GrizzlyBears, Card::SerraAngel])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::cast(P0, Card::FrostBreath),
            Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
            Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::PrecombatMain,
            },
            Action::assert(Assertion::Tapped {
                player: P1,
                card: Card::GrizzlyBears,
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P1,
                card: Card::SerraAngel,
                count: 1,
            }),
        ])];
}
