// Generated from the card store by `just card header`: notes go below the end marker.
//! Body of Knowledge {3}{U}{U}
//! Creature — Avatar, */*
//!
//! Body of Knowledge's power and toughness are each equal to the number of cards in your hand.
//! You have no maximum hand size.
//! Whenever this creature is dealt damage, draw that many cards.
// End of the generated card header.
// Provisional (unread 794fab8fbf90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BodyOfKnowledge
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
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
    ])
    .card();
