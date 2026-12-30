// Generated from the card store by `just card header`: notes go below the end marker.
//! Pip-Boy 3000 {1}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, choose one —
//! • Sort Inventory — Draw a card, then discard a card.
//! • Pick a Perk — Put a +1/+1 counter on that creature.
//! • Check Map — Untap up to two target lands.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPPED_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::PipBoy3000
    .abilities(&[
        Ability::triggered(&EQUIPPED_ATTACKS).choosing(&Modal::choose_one(&[
            Mode::new(&sequence(&[draw(you(), 1), discard(you(), 1)]), &[])
                .costed(ManaCost::NONE, Some("Sort Inventory")),
            Mode::new(
                &add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
                &[],
            )
            .costed(ManaCost::NONE, Some("Pick a Perk")),
            Mode::new(
                &Effect::Untap(target()),
                &[TargetSpec::up_to(2, TargetKind::Permanent, land())],
            )
            .costed(ManaCost::NONE, Some("Check Map")),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();
