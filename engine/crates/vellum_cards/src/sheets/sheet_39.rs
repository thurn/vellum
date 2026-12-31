//! Sticker sheet 39, "Unhinged Beast Hunt".
//!
//! {TK}{TK} — {T}: You gain 1 life.
//! {TK}{TK}{TK}{TK} — Whenever this creature attacks, tap each creature an opponent controls with
//! the same power and/or same toughness as this creature.

use super::prelude::*;
use vellum_card::SharedQuality;

static SAME_SIZE: &[SharedQuality] = &[SharedQuality::Power, SharedQuality::Toughness];

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::activated(Cost::TAP).effect(&gain_life(you(), 1))],
    &[whenever_attacks(&Effect::Tap(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
        Filter::SharesOneOf(&SAME_SIZE, &Objects::This),
    ]))))],
);
