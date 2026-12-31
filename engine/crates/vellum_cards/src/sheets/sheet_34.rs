//! Sticker sheet 34, "Sassy Gremlin Blood".
//!
//! {TK}{TK} — Whenever this creature attacks, create a Treasure token.
//! {TK}{TK}{TK}{TK}{TK} — {3}: Target creature gains flying until end of turn.

use super::prelude::*;

static TREASURE_TOKEN: &CardDef = &vellum_card_shared::tokens::TREASURE;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[whenever_attacks(&create_tokens(you(), TREASURE_TOKEN, 1))],
    &[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
)
.creating(&[TREASURE_TOKEN]);
