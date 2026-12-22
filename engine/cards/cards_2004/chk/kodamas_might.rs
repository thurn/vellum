// Generated from the card store by `just card header`: notes go below the end marker.
//! Kodama's Might {G}
//! Instant — Arcane
//!
//! Target creature gets +2/+2 until end of turn.
//! Splice onto Arcane {G} (As you cast an Arcane spell, you may reveal this card from your hand and
//! pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Phase draft b8a0e0fec06a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::KodamasMight
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::splice_onto(&ARCANE, mana("{G}")),
    ])
    .card();
