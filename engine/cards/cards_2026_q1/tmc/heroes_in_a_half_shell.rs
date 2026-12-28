// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroes in a Half Shell {W}{U}{B}{R}{G}
//! Legendary Creature — Mutant Ninja Turtle, 5/5
//!
//! Vigilance, menace, trample, haste
//! Whenever one or more Mutants, Ninjas, and/or Turtles you control deal combat damage to a player,
//! put a +1/+1 counter on each of those creatures and draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Mutants, Ninjas, and/or Turtles you control": a creature of several of these types counts
/// once.
const YOUR_HEROES: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Mutant),
        Filter::Subtype(Subtype::Ninja),
        Filter::Subtype(Subtype::Turtle),
    ]),
    yours(),
]);

pub static CARD: CardDef = Printed::HeroesInAHalfShell
    .keywords(
        Keywords::VIGILANCE
            .union(Keywords::MENACE)
            .union(Keywords::TRAMPLE)
            .union(Keywords::HASTE),
    )
    .abilities(&[Ability::triggered(&Trigger::combat_damage_batch(
        YOUR_HEROES,
        Players::EachPlayer,
    ))
    .effect(&sequence(&[
        add_counters(Objects::Carried, CounterKind::PlusOne, 1),
        draw(you(), 1),
    ]))])
    .card();
