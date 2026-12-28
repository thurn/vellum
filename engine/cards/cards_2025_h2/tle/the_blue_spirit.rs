// Generated from the card store by `just card header`: notes go below the end marker.
//! The Blue Spirit {3}{U}
//! Legendary Creature — Human Rogue Ally, 2/4
//!
//! You may cast the first creature spell you cast each turn as though it had flash.
//! Whenever a nontoken creature you control enters during combat, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A nontoken creature you control enters".
const CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        creature_you_control(),
        Filter::Not(&Filter::Token),
    ])),
);

pub static CARD: CardDef = Printed::TheBlueSpirit
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(creature()),
            when: When::AsInstant,
        })
        .only_if(&Condition::Not(&Condition::CastSpellThisTurn(
            Players::You,
            &creature(),
        ))),
        Ability::triggered(&CREATURE_ENTERS)
            .triggers_while(&Condition::During {
                turn: None,
                point: TurnPoint::Phase(TurnPhase::Combat),
            })
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPIRIT: &str = Card::TheBlueSpirit;
    const BEARS: &str = Prop::GreenCreature;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The first creature spell of a turn can be cast in combat and draws a card")
            .hand(P0, &[BEARS, BEARS])
            .battlefield(P0, &[SPIRIT, FOREST, FOREST, FOREST, FOREST])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.casts(BEARS),
                // The spell has been cast, so the next one is not the first.
                ME.deciding(DecisionKind::Priority, 1),
                Resolve,
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
                ME.deciding(DecisionKind::Priority, 1),
            ]),
        Scenario::new("A creature that enters outside combat draws nothing")
            .hand(P0, &[BEARS])
            .battlefield(P0, &[SPIRIT, FOREST, FOREST])
            .actions(&[ME.casts(BEARS), Resolve, stack(0)]),
        Scenario::new("Creature tokens that enter during combat draw nothing")
            .interaction(&[Card::RaiseTheAlarm])
            .hand(P0, &[Card::RaiseTheAlarm])
            .battlefield(P0, &[SPIRIT, Card::Plains, Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.casts(Card::RaiseTheAlarm),
                Resolve,
                stack(0),
            ]),
        Scenario::new("The Blue Spirit gives its controller's opponents no flash")
            .at(1, P0, TurnStep::PrecombatMain)
            // The creature with flash gives P1 something else to do in P0's turn.
            .hand(P1, &[BEARS, Prop::FlashCreature])
            .battlefield(P0, &[SPIRIT])
            .battlefield(P1, &[FOREST, FOREST, Card::Swamp])
            .actions(&[
                THEM.deciding(DecisionKind::Priority, 2),
                Action::assert(Assertion::CastAvailable {
                    player: P1,
                    zone: Zone::Hand,
                    card: BEARS,
                    available: false,
                }),
            ]),
    ];
}
