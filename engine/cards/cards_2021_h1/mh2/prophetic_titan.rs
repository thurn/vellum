// Generated from the card store by `just card header`: notes go below the end marker.
//! Prophetic Titan {4}{U}{R}
//! Creature — Giant Wizard, 4/4
//!
//! Delirium — When this creature enters, choose one. If there are four or more card types among
//! cards in your graveyard, choose both instead.
//! • This creature deals 4 damage to any target.
//! • Look at the top four cards of your library. Put one of them into your hand and the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

static MODES: Modal = Modal::choose_one(&[
    Mode::new(&deal_damage_to_any_target(4), &[TargetSpec::any_target()]),
    Mode::new(
        &dig(Players::You, 4, taken_into_hand(1), LibraryOrder::Random),
        &[],
    ),
])
.with_extra(&ExtraModes {
    condition: DELIRIUM,
    max: 2,
    optional: false,
});

pub static CARD: CardDef = Printed::PropheticTitan
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODES)])
    .card();
