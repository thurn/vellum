// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Renewal {2}{W}{W}
//! Enchantment
//!
//! Play with your hand revealed.
//! If you would draw a card, reveal the top card of your library instead. If it's a creature card,
//! put it into your graveyard. Otherwise, draw a card.
//! Whenever a creature is put into your graveyard from the battlefield, return it to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnduringRenewal
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HAND_REVEALED),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement::draws(Players::You)).effect(&sequence(&[
            reveal(top_of_library(&Players::You, 1)),
            if_else(
                Condition::CardIs(Objects::Those, Filter::Types(Types::CREATURE)),
                &put_into_graveyard(those()),
                &draw(you(), 1),
            ),
        ])),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Dies,
            vellum_card::Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Owned(&Players::You),
            ])),
        ))
        .effect(&return_to_hand(Objects::TriggeredOnIn(Zone::Graveyard))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Each of the three draws is replaced on its own: the creature goes to the graveyard and
        // the two lands are drawn.
        Scenario::new("Enduring Renewal replaces each draw")
            .interaction(&[Card::AncestralRecall])
            .battlefield(P0, &[Card::EnduringRenewal, Card::Island])
            .hand(P0, &[Card::AncestralRecall])
            .library(
                P0,
                &[Prop::Vanilla, Card::Island, Card::Plains, Card::Swamp],
            )
            .actions(&[
                ME.casts(Card::AncestralRecall),
                ME.targets_player(ME),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has_cards(Zone::Hand, 2),
            ]),
        Scenario::new("Enduring Renewal returns your creature that dies")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::EnduringRenewal, Card::Mountain, Prop::Vanilla])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
    ];
}
