// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenacious Hunter {2}{G}{G}
//! Creature — Crocodile, 4/4
//!
//! As long as a creature has a -1/-1 counter on it, this creature has vigilance and deathtouch.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TenaciousHunter
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::WithCounter(Some(CounterKind::MinusOne)),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(
            Keywords::VIGILANCE.union(Keywords::DEATHTOUCH),
        )],
    })])
    .card();
