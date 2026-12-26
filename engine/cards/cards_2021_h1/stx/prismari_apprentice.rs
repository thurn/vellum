// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismari Apprentice {U}{R}
//! Creature — Human Shaman, 2/2
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature can't be
//! blocked this turn. If that spell has mana value 5 or greater, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismariApprentice
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&sequence(&[
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Compare(
                Amount::ManaValue(Objects::TriggeredOn),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ),
            &add_counters(this(), CounterKind::PlusOne, 1),
        ),
    ]))])
    .card();
