// Generated from the card store by `just card header`: notes go below the end marker.
//! Fledgling Imp {2}{B}
//! Creature — Imp, 2/2
//!
//! {B}, Discard a card: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 84d1fca11273: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FledglingImp
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::discard(Filter::Any)])).effect(
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
