// Generated from the card store by `just card header`: notes go below the end marker.
//! Kroxa and Kunoros {3}{R}{W}{B}
//! Legendary Creature — Elder Giant Dog, 6/6
//!
//! Vigilance, menace, lifelink
//! Whenever Kroxa and Kunoros enters or attacks, you may exile five cards from your graveyard. When
//! you do, return target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILE_FIVE: Effect = sequence(&[
    Effect::MayPay {
        player: you(),
        cost: Cost::part(&CostPart::exile(5, Zone::Graveyard, Filter::Any)),
    },
    reflexive(if_you_do(), 2),
]);

pub static CARD: CardDef = Printed::KroxaAndKunoros
    .keywords(
        Keywords::LIFELINK
            .union(Keywords::MENACE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        when_enters(&EXILE_FIVE),
        whenever_attacks(&EXILE_FIVE).in_paragraph_before(),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
