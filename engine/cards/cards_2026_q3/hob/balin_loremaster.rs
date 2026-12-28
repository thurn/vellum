// Generated from the card store by `just card header`: notes go below the end marker.
//! Balin, Loremaster {3}{R}{R}
//! Legendary Creature — Dwarf Bard, 4/4
//!
//! Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring
//! story for the rest of the game.)
//! Whenever Balin or another Dwarf you control enters, you may discard your hand. Draw X cards,
//! where X is the number of cards discarded this way. If you have an enduring story, Balin deals X
//! damage to each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalinLoremaster
    .keywords(Keywords::STORIED)
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Enters,
        vellum_card::Subject::ThisOr(Filter::All(&[
            Filter::Subtype(Subtype::Dwarf),
            Filter::Whose(&Players::You),
        ])),
    ))
    .effect(&sequence(&[
        may(
            you(),
            &Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
        ),
        Effect::Draw {
            player: you(),
            count: Amount::DiscardedThisWayBy(Players::You),
        },
        if_then(
            Condition::Holds(you(), vellum_card::PlayerDesignation::EnduringStory),
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::DiscardedThisWayBy(Players::You),
            },
        ),
    ]))])
    .card();

