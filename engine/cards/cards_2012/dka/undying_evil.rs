// Generated from the card store by `just card header`: notes go below the end marker.
//! Undying Evil {B}
//! Instant
//!
//! Target creature gains undying until end of turn. (When it dies, if it had no +1/+1 counters on
//! it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndyingEvil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[Ability::undying()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Undying Evil brings Elite Vanguard back from Last Gasp with a +1/+1 counter",
    )
    .interaction(&[Card::LastGasp, Card::EliteVanguard])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[Card::EliteVanguard, Card::Swamp, Card::Swamp, Card::Swamp],
    )
    .hand(P0, &[Card::LastGasp, Card::UndyingEvil])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::LastGasp),
        Action::cast(P0, Card::UndyingEvil),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::EndOfCombat,
        },
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::EliteVanguard,
            kind: CounterKind::PlusOne,
            count: 1,
        }),
        Action::assert(Assertion::Pt {
            player: P0,
            card: Card::EliteVanguard,
            token: false,
            power: 3,
            toughness: 2,
        }),
    ])];
}
