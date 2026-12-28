// Generated from the card store by `just card header`: notes go below the end marker.
//! Null Profusion {4}{B}{B}
//! Enchantment
//!
//! Skip your draw step.
//! Whenever you play a card, draw a card.
//! Your maximum hand size is two.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PLAYS_A_CARD: Trigger = Trigger::plays_card(Players::You, ZoneSet::ALL, Filter::Any);

pub static CARD: CardDef = Printed::NullProfusion
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::triggered(&PLAYS_A_CARD).effect(&draw(you(), 1)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::Set(2)),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOOK: &str = Card::WizardsSpellbook;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Null Profusion does not draw when you cast a copy of a card")
            .interaction(&[BOOK, Card::PiaNalaarConsulOfRevival, Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::NullProfusion,
                    BOOK,
                    Card::Island,
                    Card::PiaNalaarConsulOfRevival,
                ],
            )
            // An unplayed land keeps the main-phase priority open for the oracle assertions.
            .hand(P0, &[Card::Island])
            .battlefield(P1, &[Prop::Vanilla])
            // Both oracles can choose the instant's casting ability while the Book resolves.
            .graveyard(P1, &[Card::LightningBolt])
            .library(P0, &[Card::Swamp])
            .rolls(&[10])
            .actions(&[
                ME.activates(BOOK, 0),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                THEM.controls(Prop::Vanilla, 0),
                ME.controls("Thopter Token", 1),
                ME.has(Zone::Hand, Card::Swamp, 0),
            ]),
        Scenario::new("Null Profusion draws for playing a land and casting a card")
            .battlefield(P0, &[Card::NullProfusion, Card::Island])
            .hand(P0, &[Card::Mountain, Prop::Vanilla])
            .library(P0, &[Card::Swamp, Card::Plains])
            .actions(&[
                ME.plays(Card::Mountain),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
