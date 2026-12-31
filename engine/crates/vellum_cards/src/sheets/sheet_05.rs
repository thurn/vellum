//! Sticker sheet 5, "Misunderstood Trapeze Elf".
//!
//! {TK}{TK} — Whenever you cast a spell, this creature gets +X/+X until end of turn, where X is
//! the amount of generic mana in that spell's mana cost.
//! {TK}{TK}{TK} — Hexproof

use super::prelude::*;

static GENERIC: Amount = Amount::GenericInCost(Objects::TriggeredOn);

pub static SHEET: SheetEntry = SheetEntry::new(
    &[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&modify(
            this(),
            &[Modification::plus_pt_by(&GENERIC, &GENERIC)],
            Duration::EndOfTurn,
        )),
    ],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    })],
);
