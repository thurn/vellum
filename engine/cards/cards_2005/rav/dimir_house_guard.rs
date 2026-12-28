// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir House Guard {3}{B}
//! Creature — Skeleton, 2/3
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Sacrifice a creature: Regenerate this creature.
//! Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirHouseGuard
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&regenerate(this())),
        Ability::transmute(mana("{1}{B}{B}")),
    ])
    .card();
