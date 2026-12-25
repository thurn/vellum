// Generated from the card store by `just card header`: notes go below the end marker.
//! Greta, Sweettooth Scourge {1}{B}{G}
//! Legendary Creature — Human Warrior, 3/3
//!
//! When Greta enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token:
//! You gain 3 life.")
//! {G}, Sacrifice a Food: Put a +1/+1 counter on target creature. Activate only as a sorcery.
//! {1}{B}, Sacrifice a Food: You draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::GretaSweettoothScourge
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::of(
            mana("{G}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Food))],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Food))],
        ))
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .card()
    .creating(&[&FOOD]);
