// Generated from the card store by `just card header`: notes go below the end marker.
//! Old Fat Spider {4}{G}{G}
//! Creature — Spider, 6/7
//!
//! Reach
//! This creature can't be blocked by creatures with power 2 or less.
//! Whenever this creature becomes the target of a spell or ability an opponent controls, draw a
//! card.
// End of the generated card header.
// Provisional (unread 3398dedff150, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OldFatSpider
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
                    vellum_card::Subject::This,
                )
                .whose(Players::EachOpponent)
            },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
