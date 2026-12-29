// Generated from the card store by `just card header`: notes go below the end marker.
//! Retched Wretch {2}{B}
//! Creature — Goblin, 4/2
//!
//! When this creature dies, if it had a -1/-1 counter on it, return it to the battlefield under its
//! owner's control and it loses all abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HAD_MINUS_COUNTER: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::MinusOne),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

static RETURN_WITHOUT_ABILITIES: PutOnto = PutOnto {
    objects: Objects::TriggeredOnIn(Zone::Graveyard),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[Modification::LoseAllAbilities],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::RetchedWretch
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&HAD_MINUS_COUNTER)
        .effect(&put_onto_battlefield(&RETURN_WITHOUT_ABILITIES))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
