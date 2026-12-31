//! Sticker sheet 38, "Unique Charmed Pants".
//!
//! {TK}{TK} — {T}: Add one mana of any color.
//! {TK}{TK}{TK} — Whenever this creature attacks, if it's not a Brushwagg, it gets +X/+0 until end
//! of turn, where X is the number of supertypes, card types, and subtypes it has.

use super::prelude::*;

static TYPE_WORDS: Amount = Amount::TypeWordCount(Objects::This);

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::mana(Cost::TAP, ManaSet::any_color(1))],
    &[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(&TYPE_WORDS, &Amount::Fixed(0))],
        Duration::EndOfTurn,
    ))
    .only_if(&Condition::Is(
        Objects::This,
        Filter::Not(&Filter::Subtype(Subtype::Brushwagg)),
    ))],
);
