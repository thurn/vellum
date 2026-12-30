// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotus Blossom {2}
//! Artifact
//!
//! At the beginning of your upkeep, you may put a petal counter on this artifact.
//! {T}, Sacrifice this artifact: Add X mana of any one color, where X is the number of petal
//! counters on this artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotusBlossom
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Petal, 1))),
        Ability::mana_of(
            tap_and_sacrifice(),
            &[Term::counted_of_one_color(Amount::Counters(
                Objects::This,
                CounterKind::Petal,
            ))],
        )
        .where_x(),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
