// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloud, Midgar Mercenary {W}{W}
//! Legendary Creature — Human Soldier Mercenary, 2/1
//!
//! When Cloud enters, search your library for an Equipment card, reveal it, put it into your hand,
//! then shuffle.
//! As long as Cloud is equipped, if a triggered ability of Cloud or an Equipment attached to it
//! triggers, that ability triggers an additional time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT: Filter = Filter::Subtype(Subtype::Equipment);

/// "If a triggered ability of Cloud or an Equipment attached to it triggers, that ability triggers
/// an additional time."
static TRIGGERS_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::ThisOrAttached(&EQUIPMENT),
        cause: TriggerCause::Any,
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::CloudMidgarMercenary
    .abilities(&[
        when_enters(&search(you(), EQUIPMENT, Found::RevealToHand)),
        Ability::rule_change(&TRIGGERS_AGAIN)
            .only_if(&Condition::Is(Objects::This, Filter::Equipped)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Cloud doesn't double another creature's Skullclamp trigger")
                .interaction(&[Card::LoxodonWarhammer, Card::Skullclamp, Card::Memnite])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::CloudMidgarMercenary,
                        Card::LoxodonWarhammer,
                        Card::Skullclamp,
                        Card::Memnite,
                        Card::Wastes,
                        Card::Wastes,
                        Card::Wastes,
                        Card::Wastes,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::activate(P0, Card::LoxodonWarhammer, 1),
                    Action::choose(P0, DecisionKind::Target, Card::CloudMidgarMercenary),
                    Action::activate(P0, Card::Skullclamp, 2),
                    Action::choose(P0, DecisionKind::Target, Card::Memnite),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::CloudMidgarMercenary,
                        token: false,
                        power: 5,
                        toughness: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::Memnite),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 2,
                    }),
                ]),
        ];
}
