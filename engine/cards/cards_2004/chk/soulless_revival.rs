// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulless Revival {1}{B}
//! Instant — Arcane
//!
//! Return target creature card from your graveyard to your hand.
//! Splice onto Arcane {1}{B} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Phase draft 893b9be49f2e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::SoullessRevival
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::splice_onto(&ARCANE, mana("{1}{B}")),
    ])
    .card();
