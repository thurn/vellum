// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulture, Feathered Fiend {2}{U}{U}
//! Legendary Creature — Human Artificer Villain, 2/4
//!
//! Flying
//! Whenever one or more creatures you control with flying deal combat damage to a player, put a
//! +1/+1 counter on each of those creatures and draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VultureFeatheredFiend
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::combat_damage_batch(
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Keywords(Keywords::FLYING),
        ]),
        Players::EachPlayer,
    ))
    .effect(&sequence(&[
        add_counters(Objects::Carried, CounterKind::PlusOne, 1),
        draw(you(), 1),
    ]))])
    .card();
