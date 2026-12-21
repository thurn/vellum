// Generated from the card store by `just card header`: notes go below the end marker.
//! Hideous Laughter {2}{B}{B}
//! Instant — Arcane
//!
//! All creatures get -2/-2 until end of turn.
//! Splice onto Arcane {3}{B}{B} (As you cast an Arcane spell, you may reveal this card from your
//! hand and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Phase draft 3cc576b974fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::HideousLaughter
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
        Ability::splice_onto(&ARCANE, mana("{3}{B}{B}")),
    ])
    .card();
