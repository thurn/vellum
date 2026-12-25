// Generated from the card store by `just card header`: notes go below the end marker.
//! Depth Defiler {3}{U}{U}
//! Creature — Eldrazi, 3/5
//!
//! Devoid (This card has no color.)
//! Kicker {C} (You may pay an additional {C} as you cast this spell.)
//! When you cast this spell, choose one. If it was kicked, choose both instead.
//! • Return target creature to its owner's hand.
//! • Target player draws two cards, then discards a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Choose one. If it was kicked, choose both instead."
const MODES: Modal = Modal::choose_one(&[
    Mode::new(&return_to_hand(target()), &[TargetSpec::creature()]),
    Mode::new(
        &sequence(&[draw(target_player(), 2), discard(target_player(), 1)]),
        &[TargetSpec::player()],
    ),
])
.with_extra(&ExtraModes {
    condition: Condition::Paid(CastingKind::Kicker),
    max: 2,
    optional: false,
});

pub static CARD: CardDef = Printed::DepthDefiler
    .keywords(Keywords::DEVOID)
    .casting(&[CastingOption::Kicker {
        cost: mana("{C}"),
        min_x: 0,
        parts: &[],
    }])
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .choosing(&MODES)])
    .card();
