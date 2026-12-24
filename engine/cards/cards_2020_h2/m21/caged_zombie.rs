// Generated from the card store by `just card header`: notes go below the end marker.
//! Caged Zombie {2}{B}
//! Creature — Zombie, 2/3
//!
//! {1}{B}, {T}: Each opponent loses 2 life. Activate only if a creature died this turn.
// End of the generated card header.
// Phase draft 9c04cd9df711: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
