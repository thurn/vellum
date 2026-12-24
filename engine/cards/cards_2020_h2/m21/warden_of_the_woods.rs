// Generated from the card store by `just card header`: notes go below the end marker.
//! Warden of the Woods {4}{G}{G}
//! Creature — Treefolk, 5/7
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Whenever this creature becomes the target of a spell or ability an opponent controls, you may
//! draw two cards.
// End of the generated card header.
// Provisional (unread f88e439a696e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WardenOfTheWoods
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
                vellum_card::Subject::This,
            )
            .whose(Players::EachOpponent)
        },
    )
    .effect(&may(you(), &draw(you(), 2)))])
    .card();
