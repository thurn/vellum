// Generated from the card store by `just card header`: notes go below the end marker.
//! Tishana, Voice of Thunder {5}{G}{U}
//! Legendary Creature — Merfolk Shaman, */*
//!
//! Tishana's power and toughness are each equal to the number of cards in your hand.
//! You have no maximum hand size.
//! When Tishana enters, draw a card for each creature you control.
// End of the generated card header.
// Provisional (unread 4685f1a797ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TishanaVoiceOfThunder
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&hand_of(&Players::You)),
                &Amount::Count(&hand_of(&Players::You)),
            )],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        }),
    ])
    .card();
