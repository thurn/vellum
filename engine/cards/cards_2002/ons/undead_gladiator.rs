// Generated from the card store by `just card header`: notes go below the end marker.
//! Undead Gladiator {1}{B}{B}
//! Creature — Zombie Barbarian, 3/1
//!
//! {1}{B}, Discard a card: Return this card from your graveyard to your hand. Activate only during
//! your upkeep.
//! Cycling {1}{B} ({1}{B}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft e2a34081b878: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndeadGladiator
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::discard(Filter::Any)]))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .in_graveyard()
            .effect(&return_to_hand(this())),
        Ability::cycling(mana("{1}{B}")),
    ])
    .card();
