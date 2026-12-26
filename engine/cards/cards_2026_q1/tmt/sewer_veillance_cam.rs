// Generated from the card store by `just card header`: notes go below the end marker.
//! Sewer-veillance Cam {U}
//! Artifact
//!
//! Flash
//! When this artifact enters or leaves the battlefield, you may tap or untap target creature.
//! {3}{U}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (unread 1d8a52ad9390, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = may(
    you(),
    &if_else(
        Condition::Is(target(), Filter::Tapped),
        &Effect::Untap(target()),
        &Effect::Tap(target()),
    ),
);

pub static CARD: CardDef = Printed::SewerVeillanceCam
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::creature())
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::SACRIFICE]))
            .effect(&draw(you(), 2)),
    ])
    .card();
