// Generated from the card store by `just card header`: notes go below the end marker.
//! Rayne, Academy Chancellor {2}{U}
//! Legendary Creature — Human Wizard, 1/1
//!
//! Whenever you or a permanent you control becomes the target of a spell or ability an opponent
//! controls, you may draw a card. You may draw an additional card if Rayne is enchanted.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::RayneAcademyChancellor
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
    .effect(&sequence(&[
        may(you(), &draw(you(), 1)),
        if_then(
            Condition::Is(this(), Filter::Enchanted { ours: false }),
            &may(you(), &draw(you(), 1)),
        ),
    ]))])
    .card();
