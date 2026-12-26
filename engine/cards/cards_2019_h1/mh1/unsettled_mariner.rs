// Generated from the card store by `just card header`: notes go below the end marker.
//! Unsettled Mariner {W}{U}
//! Creature — Shapeshifter, 2/2
//!
//! Changeling (This card is every creature type.)
//! Whenever you or a permanent you control becomes the target of a spell or ability an opponent
//! controls, counter that spell or ability unless its controller pays {1}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::UnsettledMariner
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::triggered(
        &Trigger::YOU_BECOME_TARGET_OF_SPELL_OR_ABILITY
            .whose(Players::EachOpponent)
            .also(
                &const {
                    Trigger::of(
                        TriggerEvent::BecomesTargetOfSpellOrAbility,
                        Subject::A(Filter::Whose(&Players::You)),
                    )
                    .whose(Players::EachOpponent)
                },
            ),
    )
    .effect(&unless(
        &counter(Objects::TriggeredOn),
        controller_of(Objects::TriggeredOn),
        Cost::mana(mana("{1}")),
    ))])
    .card();
