// Generated from the card store by `just card header`: notes go below the end marker.
//! Caged Zombie {2}{B}
//! Creature — Zombie, 2/3
//!
//! {1}{B}, {T}: Each opponent loses 2 life. Activate only if a creature died this turn.
// End of the generated card header.
// Provisional (unread 9c04cd9df711, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CagedZombie
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&lose_life(each_opponent(), 2)),
    ])
    .card();
