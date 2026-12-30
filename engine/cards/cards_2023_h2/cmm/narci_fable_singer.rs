// Generated from the card store by `just card header`: notes go below the end marker.
//! Narci, Fable Singer {1}{W}{B}{G}
//! Legendary Creature — Human Bard, 3/3
//!
//! Lifelink
//! Whenever you sacrifice an enchantment, draw a card.
//! Whenever the final chapter ability of a Saga you control resolves, each opponent loses X life
//! and you gain X life, where X is that Saga's mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SAGA_MANA_VALUE: Amount = Amount::ManaValue(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::NarciFableSinger
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Types(Types::ENCHANTMENT)),
                )
            },
        )
        .effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::final_saga_chapter_resolves(Players::You)).effect(&sequence(
            &[
                Effect::LoseLife {
                    player: each_opponent(),
                    amount: SAGA_MANA_VALUE,
                },
                Effect::GainLife {
                    player: you(),
                    amount: SAGA_MANA_VALUE,
                },
            ],
        )),
    ])
    .card();
