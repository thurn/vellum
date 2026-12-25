// Generated from the card store by `just card header`: notes go below the end marker.
//! Seasoned Hallowblade {1}{W}
//! Creature — Human Warrior, 3/1
//!
//! Discard a card: Tap this creature. It gains indestructible until end of turn. (Damage and
//! effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread 8095d22664a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeasonedHallowblade
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&sequence(&[
            Effect::Tap(this()),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
