// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlewing Mystic {1}{U}
//! Creature — Bird Wizard, 2/1
//!
//! Kicker {R} (You may pay an additional {R} as you cast this spell.)
//! Flying
//! When this creature enters, if it was kicked, discard your hand, then draw two cards.
// End of the generated card header.
// Provisional (unread 1e9da05314c0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlewingMystic
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .joined(&[vellum_card::Join::Then])
        .effect(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            draw(you(), 2),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
