//! Sticker sheet 17, "Goblin Coward Parade".
//!
//! {TK}{TK} — Mentor
//! {TK}{TK}{TK} — When this permanent leaves the battlefield, you may destroy target creature with power 4 or
//! greater.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::mentor()],
    &[Ability::triggered(&Trigger::LEAVES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&may(you(), &destroy(target())))],
);
