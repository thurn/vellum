// Generated from the card store by `just card header`: notes go below the end marker.
//! Ray Fillet, Man Ray {3}{U}
//! Legendary Creature — Fish Mutant, 3/3
//!
//! Flying
//! When Ray Fillet enters, create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this
//! token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
//! {2}, Remove a +1/+1 counter from a creature you control: Draw a card.
// End of the generated card header.
// Provisional (unread 4d1fec053dac, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::RayFilletManRay
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &MUTAGEN, 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove_counter_from(
                CounterKind::PlusOne,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&MUTAGEN]);
