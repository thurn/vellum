// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Dragon Engine {3}
//! Artifact Creature — Phyrexian Dragon, 2/2
//!
//! Double strike
//! When this creature enters from your graveyard, you may discard your hand. If you do, draw three
//! cards.
//! Unearth {3}{R}{R}
//! (Melds with Mishra, Claimed by Gix.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_FROM_YOUR_GRAVEYARD: Trigger = Trigger::of(
    vellum_card::TriggerEvent::EntersFrom(Zone::Graveyard),
    vellum_card::Subject::This,
)
.whose(Players::You);

pub static CARD: CardDef = card_with_shape(
    Card::PhyrexianDragonEngine,
    PrintedShape::PhyrexianDragonEngine,
    &[Printed::PhyrexianDragonEngine
        .keywords(Keywords::DOUBLE_STRIKE)
        .abilities(&[
            Ability::triggered(&ENTERS_FROM_YOUR_GRAVEYARD).effect(&sequence(&[
                may(
                    you(),
                    &Effect::Discard {
                        player: you(),
                        count: Amount::Count(&hand_of(&Players::You)),
                    },
                ),
                if_then(if_you_do(), &draw(you(), 3)),
            ])),
            Ability::unearth(mana("{3}{R}{R}"), 2),
            Ability::unearth_exile(),
        ])],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Unearthed Phyrexian Dragon Engine lets you discard your hand and draw three cards",
        )
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .graveyard(P0, &[Card::PhyrexianDragonEngine])
        .hand(P0, &[Prop::Vanilla])
        .library(P0, &[Card::Island, Card::Swamp, Card::Forest, Card::Plains])
        .actions(&[
            ME.activates(Card::PhyrexianDragonEngine, 1),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ME.has_cards(Zone::Hand, 3),
        ]),
        Scenario::new(
            "Unearthed Phyrexian Dragon Engine with an empty hand still lets you draw three cards",
        )
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .graveyard(P0, &[Card::PhyrexianDragonEngine])
        .library(P0, &[Card::Island, Card::Swamp, Card::Forest, Card::Plains])
        .actions(&[
            ME.activates(Card::PhyrexianDragonEngine, 1),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has_cards(Zone::Hand, 3),
        ]),
    ];
}
