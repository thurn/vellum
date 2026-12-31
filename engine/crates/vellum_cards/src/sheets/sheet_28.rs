//! Sticker sheet 28, "Cool Fluffy Loxodon".
//!
//! {TK}{TK} — When this permanent leaves the battlefield, draw a card.
//! {TK}{TK}{TK}{TK}{TK} — Whenever a creature enters under your control, this permanent becomes a
//! 13/13 Eldrazi creature in addition to its other types until end of turn.

use super::prelude::*;

const CREATURE_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(creature_you_control()),
);

pub static SHEET: SheetEntry = SheetEntry::new(
    &[when_leaves(&draw(you(), 1))],
    &[Ability::triggered(&CREATURE_ENTERS).effect(&modify(
        this(),
        &[
            Modification::AddTypes(Types::CREATURE),
            Modification::AddSubtype(Subtype::Eldrazi),
            Modification::SetBasePt(&Amount::Fixed(13), &Amount::Fixed(13)),
        ],
        Duration::EndOfTurn,
    ))],
);
