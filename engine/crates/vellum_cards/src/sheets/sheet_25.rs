//! Sticker sheet 25, "Giant Mana Cake".
//!
//! {TK}{TK} — When this permanent leaves the battlefield, create two Food tokens.
//! {TK}{TK}{TK}{TK} — When this permanent dies, destroy target nonland permanent.

use super::prelude::*;
use vellum_card_shared::tokens::FOOD;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[when_leaves(&create_tokens(you(), &FOOD, 2))],
    &[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&destroy(target()))],
)
.creating(&[&FOOD]);
