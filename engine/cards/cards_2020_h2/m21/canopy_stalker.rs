// Generated from the card store by `just card header`: notes go below the end marker.
//! Canopy Stalker {3}{G}
//! Creature — Cat, 4/2
//!
//! This creature must be blocked if able.
//! When this creature dies, you gain 1 life for each creature that died this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanopyStalker
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DIES).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Scryb Sprites must block Canopy Stalker")
        .interaction(&[Card::ScrybSprites])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::CanopyStalker])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::ScrybSprites])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::answer(P1, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::pass(P0),
            Action::choose(P0, DecisionKind::Attacker, Card::CanopyStalker),
            Action::AdvanceTo {
                turn: 3,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(Card::ScrybSprites),
                count: 1,
            }),
        ])];
}
