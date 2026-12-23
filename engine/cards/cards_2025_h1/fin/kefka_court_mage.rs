// Generated from the card store by `just card header`: notes go below the end marker.
//! Kefka, Court Mage {2}{U}{B}{R}
//! Legendary Creature — Human Wizard, 4/5
//!
//! Whenever Kefka enters or attacks, each player discards a card. Then you draw a card for each
//! card type among cards discarded this way.
//! {8}: Each opponent sacrifices a permanent of their choice. Transform Kefka. Activate only as a
//! sorcery.
//!
//! Kefka, Ruler of Ruin
//! Legendary Creature — Avatar Wizard, 5/7
//!
//! Flying
//! Whenever an opponent loses life during your turn, you draw that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each player discards a card. Then you draw a card for each card type among cards discarded this
/// way."
static DISCARD_AND_DRAW: Effect = sequence(&[
    discard(each_player(), 1),
    Effect::Draw {
        player: you(),
        count: Amount::CardTypesAmong(&Objects::Those),
    },
]);

pub static CARD: CardDef = card_with_shape(
    Card::KefkaCourtMage,
    PrintedShape::KefkaCourtMage,
    &[
        Printed::KefkaCourtMage.abilities(&[
            when_enters(&DISCARD_AND_DRAW),
            whenever_attacks(&DISCARD_AND_DRAW).in_paragraph_before(),
            Ability::activated(Cost::mana(mana("{8}")))
                .as_a_sorcery()
                .effect(&sequence(&[
                    sacrifice_chosen(each_opponent(), Filter::Any, 1),
                    transform(this()),
                ])),
        ]),
        Printed::KefkaRulerOfRuin
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(
                &const { Trigger::loses_life(Players::EachOpponent) },
            )
            .only_if(&Condition::TurnOf(Players::You))
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Carried,
            })]),
    ],
);
