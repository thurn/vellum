// Generated from the card store by `just card header`: notes go below the end marker.
//! Hushbringer {1}{W}
//! Creature — Faerie, 1/2
//!
//! Flying, lifelink
//! Creatures entering or dying don't cause abilities to trigger.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE: Filter = Filter::Types(Types::CREATURE);

static ENTERING: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::EnteringCausesNoTriggers(CREATURE),
    when: When::AsUsual,
};

static DYING: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::DyingCausesNoTriggers(CREATURE),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::Hushbringer
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::rule_change(&ENTERING),
        Ability::rule_change(&DYING).in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Hushbringer stops a creature's dies trigger")
            .interaction(&[Card::HighlandGame, Card::Shock])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Hushbringer, Card::HighlandGame, Card::Mountain])
            .hand(P0, &[Card::Shock])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Shock),
                Action::choose(P0, DecisionKind::Target, Card::HighlandGame),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::HighlandGame),
                    count: 1,
                }),
            ])];
}
