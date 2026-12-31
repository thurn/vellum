// Generated from the card store by `just card header`: notes go below the end marker.
//! Spike Breeder {3}{G}
//! Creature — Spike, 0/0
//!
//! This creature enters with three +1/+1 counters on it.
//! {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
//! {2}, Remove a +1/+1 counter from this creature: Create a 1/1 green Spike creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SPIKE: CardDef = unprinted_token(
    "Spike Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Spike]),
    Colors::GREEN,
    Some((1, 1)),
)
.card();

pub static CARD: CardDef = Printed::SpikeBreeder
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&create_tokens(you(), &SPIKE, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&SPIKE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
