// Generated from the card store by `just card header`: notes go below the end marker.
//! Divining Duelist {2}{U}
//! Creature — Merfolk Wizard, 3/2
//!
//! Flash
//! When this creature enters, choose one —
//! • Tap target creature.
//! • Untap target creature.
//! • Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 76ace9285f9e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiviningDuelist
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
            Mode::new(&Effect::Untap(target()), &[TargetSpec::creature()]),
            Mode::new(&sequence(&[draw(you(), 1), discard(you(), 1)]), &[]),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
