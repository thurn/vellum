// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrosavant {3}{B}{B}{B}
//! Creature — Zombie Giant, 5/5
//!
//! {3}{B}{B}, Sacrifice a creature: Return this card from your graveyard to the battlefield.
//! Activate only during your upkeep.
// End of the generated card header.
// Provisional (unread adbaa001855f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Necrosavant
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{B}{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .only_if(&Condition::During {
        turn: Some(Players::You),
        point: TurnPoint::Step(TurnStep::Upkeep),
    })
    .in_graveyard()
    .effect(&return_to_battlefield(this()))])
    .card();
