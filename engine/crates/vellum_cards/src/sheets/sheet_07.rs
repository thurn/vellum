//! Sticker sheet 7, "Carnival Elephant Meteor".
//!
//! {TK}{TK} — Sacrifice this permanent: Draw two cards.
//! {TK}{TK}{TK} — Whenever this creature attacks, proliferate.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[
        Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::SACRIFICE]))
            .effect(&draw(you(), 2)),
    ],
    &[whenever_attacks(&Effect::Proliferate)],
);
