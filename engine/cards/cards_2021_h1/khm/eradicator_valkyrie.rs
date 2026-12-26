// Generated from the card store by `just card header`: notes go below the end marker.
//! Eradicator Valkyrie {2}{B}{B}
//! Creature — Angel Berserker, 4/3
//!
//! Flying, lifelink, hexproof from planeswalkers
//! Boast — {1}{B}, Sacrifice a creature: Each opponent sacrifices a creature or planeswalker.
//! (Activate only if this creature attacked this turn and only once each turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EradicatorValkyrie
    .keywords(
        Keywords::FLYING
            .union(Keywords::LIFELINK)
            .union(Keywords::HEXPROOF_FROM_PLANESWALKERS),
    )
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::sacrifice(creature())]))
            .effect(&sacrifice_chosen(
                each_opponent(),
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                1,
            ))
            .boast(),
    ])
    .card();
