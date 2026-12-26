// Generated from the card store by `just card header`: notes go below the end marker.
//! Ugin's Conjurant {X}
//! Creature — Spirit Monk, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that
//! damage and remove that many +1/+1 counters from this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UginsConjurant
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::replacing(&Replacement::prevents_damage_removing_that_many(
            CounterKind::PlusOne,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONJURANT: &str = Card::UginsConjurant;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ugin's Conjurant removes counters instead of taking damage")
                .interaction(&[Card::Shock])
                .hand(P0, &[CONJURANT])
                .hand(P1, &[Card::Shock])
                .battlefield(P0, &[Card::Wastes, Card::Wastes, Card::Wastes])
                .battlefield(P1, &[Card::Mountain])
                .actions(&[
                    ME.casts(CONJURANT),
                    ME.x(3),
                    Resolve,
                    ME.counters(CONJURANT, CounterKind::PlusOne, 3),
                    ME.passes(),
                    THEM.casts(Card::Shock),
                    THEM.targets(CONJURANT),
                    ME.counters(CONJURANT, CounterKind::PlusOne, 1),
                ]),
        ];
}
