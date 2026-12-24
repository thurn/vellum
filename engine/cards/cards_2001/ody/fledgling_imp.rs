// Generated from the card store by `just card header`: notes go below the end marker.
//! Fledgling Imp {2}{B}
//! Creature — Imp, 2/2
//!
//! {B}, Discard a card: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 84d1fca11273, rulings, ui): `just set debt` says what is left to settle.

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
