// Generated from the card store by `just card header`: notes go below the end marker.
//! Festival {W}
//! Instant
//!
//! Cast this spell only during an opponent's upkeep.
//! Creatures can't attack this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_ATTACKS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Attack(permanents(creature())),
    when: When::Never,
};

pub static CARD: CardDef = Printed::Festival
    .cast_only_if(&during(
        Some(Players::EachOpponent),
        TurnPoint::Step(TurnStep::Upkeep),
    ))
    .abilities(&[Ability::spell().effect(&change_rule(&NO_ATTACKS, Duration::EndOfTurn))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FESTIVAL: &str = Card::Festival;
    const BEARS: &str = Card::GrizzlyBears;
    const GOBLIN: &str = Card::RagingGoblin;

    pub const SCENARIOS: &[Scenario] = &[
        // Neither the creature already there nor one with haste that arrives after Festival
        // resolves can attack.
        Scenario::new("Festival stops creatures that arrive later from attacking")
            .at(2, P1, TurnStep::Upkeep)
            .battlefield(P0, &[Card::Plains])
            .hand(P0, &[FESTIVAL])
            .library(P0, &[Card::Plains; 3])
            .battlefield(P1, &[Card::Mountain, BEARS])
            .hand(P1, &[GOBLIN])
            .library(P1, &[Card::Mountain; 3])
            .actions(&[
                ME.casts(FESTIVAL),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(GOBLIN),
                Resolve,
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.controls(GOBLIN, 1),
                ME.has(Zone::Graveyard, FESTIVAL, 1),
            ]),
    ];
}
