// Generated from the card store by `just card header`: notes go below the end marker.
//! Leovold, Emissary of Trest {B}{G}{U}
//! Legendary Creature — Elf Advisor, 3/3
//!
//! Each opponent can't draw more than one card each turn.
//! Whenever you or a permanent you control becomes the target of a spell or ability an opponent
//! controls, you may draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::LeovoldEmissaryOfTrest
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::ONE_DRAW_EACH_TURN),
            when: When::AsUsual,
        }),
        Ability::triggered(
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
        .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
