// Generated from the card store by `just card header`: notes go below the end marker.
//! Liege of the Pit {5}{B}{B}{B}
//! Creature — Demon, 7/7
//!
//! Flying, trample
//! At the beginning of your upkeep, sacrifice a creature other than this creature. If you can't,
//! this creature deals 7 damage to you.
//! Morph {B}{B}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its morph cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiegeOfThePit
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&const { Trigger::step(TurnStep::Upkeep, Players::You) }).effect(
            &sequence(&[
                sacrifice_another(you(), creature()),
                if_then(Condition::Not(&Condition::Did), &deal_damage_to(you(), 7)),
            ]),
        ),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{B}{B}{B}{B}")))])
    .card();
