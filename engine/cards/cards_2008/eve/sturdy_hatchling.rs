// Generated from the card store by `just card header`: notes go below the end marker.
//! Sturdy Hatchling {3}{G/U}
//! Creature — Elemental, 6/6
//!
//! This creature enters with four -1/-1 counters on it.
//! {G/U}: This creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
//! Whenever you cast a green spell, remove a -1/-1 counter from this creature.
//! Whenever you cast a blue spell, remove a -1/-1 counter from this creature.
// End of the generated card header.
// Provisional (unread 28c3818c5fb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SturdyHatchling
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(4),
        )),
        Ability::activated(Cost::mana(mana("{G/U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::GREEN)))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
    ])
    .card();
