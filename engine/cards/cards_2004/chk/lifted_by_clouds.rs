// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifted by Clouds {2}{U}
//! Instant — Arcane
//!
//! Target creature gains flying until end of turn.
//! Splice onto Arcane {1}{U} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Phase draft f29c243f8bd1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::LiftedByClouds
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::splice_onto(&ARCANE, mana("{1}{U}")),
    ])
    .card();
