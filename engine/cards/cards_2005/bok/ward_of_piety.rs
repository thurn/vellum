// Generated from the card store by `just card header`: notes go below the end marker.
//! Ward of Piety {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! {1}{W}: The next 1 damage that would be dealt to enchanted creature this turn is dealt to any
//! target instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const TO_ENCHANTED: &DamageMatch = &DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Permanents(Objects::AttachedTo)),
    combat: None,
};

pub static CARD: CardDef = Printed::WardOfPiety
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::any_target())
            .effect(&Effect::ReplaceDamage {
                matching: TO_ENCHANTED,
                rewrite: Rewrite::RedirectNext {
                    amount: RedirectedAmount::Fixed(1),
                    to: Recipients::target(SpecIx::new(0)),
                    choose_source: false,
                },
                duration: Duration::EndOfTurn,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ward of Piety redirects a Lightning Bolt's damage to a player")
                .interaction(&[Card::LightningBolt, Card::SilvercoatLion])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::SilvercoatLion,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[Card::WardOfPiety])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::Mountain])
                .hand(P1, &[Card::LightningBolt])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::WardOfPiety),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::activate(P0, Card::WardOfPiety, 1),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::activate(P0, Card::WardOfPiety, 1),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P1, Card::LightningBolt),
                    Action::choose(P1, DecisionKind::Target, Card::SilvercoatLion),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::LightningBolt),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::WardOfPiety,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::SilvercoatLion,
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 18,
                    }),
                ]),
        ];
}
