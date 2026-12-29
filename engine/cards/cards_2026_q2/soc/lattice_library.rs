// Generated from the card store by `just card header`: notes go below the end marker.
//! Lattice Library {X}{G}{G}
//! Enchantment
//!
//! This enchantment enters with X study counters on it.
//! When this enchantment enters and whenever you cast your first spell with {X} in its mana cost
//! each turn, create a 0/0 green and blue Fractal creature token. Put a number of +1/+1 counters on
//! it equal to the number of study counters on this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lattice Library
static FRACTAL: CardDef = Token::FractalToken.card();

const ENTERS_OR_FIRST_X: Trigger = Trigger::ENTERS.also(
    &const {
        Trigger::casts(Players::You, Filter::ManaCostHasX).numbered(CastNumber::ByCasterMatching(1))
    },
);

pub static CARD: CardDef = Printed::LatticeLibrary
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Study,
            &Amount::X,
        )),
        Ability::triggered(&ENTERS_OR_FIRST_X).effect(&sequence(&[
            create_tokens(you(), &FRACTAL, 1),
            Effect::AddCounters {
                objects: those(),
                kind: CounterKind::PlusOne,
                count: Amount::Counters(Objects::This, CounterKind::Study),
            },
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card()
    .creating(&[&FRACTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
