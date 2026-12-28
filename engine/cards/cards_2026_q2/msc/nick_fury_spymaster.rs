// Generated from the card store by `just card header`: notes go below the end marker.
//! Nick Fury, Spymaster {4}{W}
//! Legendary Creature — Human Spy Hero, 4/4
//!
//! First strike
//! Whenever a creature you control attacks alone, draw a card. Then you may put a creature card
//! with mana value 3 or less from your hand onto the battlefield. It enters tapped and attacking
//! and gains indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Defenders, Subject};
const SMALL_CREATURE: Filter = Filter::All(&[
    creature(),
    Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
]);

pub static CARD: CardDef = Printed::NickFurySpymaster
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(
        &const { Trigger::attacks_alone(Subject::A(creature_you_control()), Players::You) },
    )
    .effect(&sequence(&[
        draw(you(), 1),
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &Players::You, SMALL_CREATURE),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: true,
            linked: false,
            attacking: Some(Attacking::Players(Defenders::EachOpponent)),
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }),
        modify(
            those(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
