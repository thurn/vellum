// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistcutter Hydra {X}{G}
//! Creature — Hydra, 0/0
//!
//! This spell can't be countered.
//! Haste, protection from blue
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 84272e914aa8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistcutterHydra
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLUE,
            ))],
        }),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mistcutter Hydra returned from exile has no counters and dies")
                .interaction(&[Card::BanishingLight, Card::Disenchant])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
                .hand(P0, &[Card::BanishingLight])
                .library(P0, &[Card::Island; 20])
                .battlefield(
                    P1,
                    &[Card::Forest, Card::Forest, Card::Plains, Card::Plains],
                )
                .hand(P1, &[Card::MistcutterHydra, Card::Disenchant])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P1, Card::MistcutterHydra),
                    Action::answer(P1, DecisionKind::X, Pick::Number { n: 3 }),
                    Action::pass(P1),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::cast(P0, Card::BanishingLight),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P1, Card::Disenchant),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 4,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::BanishingLight),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::Disenchant),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::MistcutterHydra),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::MistcutterHydra,
                        count: 0,
                    }),
                ]),
        ];
}
