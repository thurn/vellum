// Generated from the card store by `just card header`: notes go below the end marker.
//! Riftsweeper {1}{G}
//! Creature — Elf Shaman, 2/2
//!
//! When this creature enters, choose target face-up exiled card. Its owner shuffles it into their
//! library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Riftsweeper
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::exiled_card(Filter::Not(&Filter::FaceDown)))
        .effect(&shuffle_into(Players::OwnerOf(target()), target()))])
    .card();
