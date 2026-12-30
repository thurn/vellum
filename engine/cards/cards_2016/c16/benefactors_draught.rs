// Generated from the card store by `just card header`: notes go below the end marker.
//! Benefactor's Draught {1}{G}
//! Instant
//!
//! Untap all creatures. Until end of turn, whenever a creature an opponent controls blocks, draw a
//! card.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Blocks { what: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::BenefactorsDraught
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Untap(permanents(Filter::Types(Types::CREATURE))),
            grant_trigger(1),
            draw(you(), 1),
        ])),
        Ability::triggered(&TRIGGER_0.until(Duration::EndOfTurn)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRAUGHT: &str = Card::BenefactorsDraught;

    pub const SCENARIOS: &[Scenario] = &[
        // One card from the spell itself and one for the block.
        Scenario::new("a creature that arrives after the spell and blocks draws a card")
            .hand(P0, &[DRAUGHT])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[Prop::GreenCreature, Card::Forest, Card::Forest])
            .hand(P1, &[Prop::FlashCreature])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.casts(DRAUGHT),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.passes(),
                THEM.casts(Prop::FlashCreature),
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::FlashCreature),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
