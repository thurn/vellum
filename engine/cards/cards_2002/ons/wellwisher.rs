// Generated from the card store by `just card header`: notes go below the end marker.
//! Wellwisher {1}{G}
//! Creature — Elf, 1/1
//!
//! {T}: You gain 1 life for each Elf on the battlefield.
// End of the generated card header.
// Provisional (unread ba77bf90baa2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wellwisher
    .abilities(&[Ability::activated(Cost::TAP).effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&permanents(Filter::Subtype(Subtype::Elf))),
    })])
    .card();
