// Generated from the card store by `just card header`: notes go below the end marker.
//! Face of Fear {5}{B}
//! Creature — Horror, 3/4
//!
//! {2}{B}, Discard a card: This creature gains fear until end of turn. (It can't be blocked except
//! by artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (unread 42a2d0aafa37, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaceOfFear
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::discard(Filter::Any)])).effect(
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::FEAR)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
