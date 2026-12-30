// Generated from the card store by `just card header`: notes go below the end marker.
//! Drakestown Forgotten {4}{B}
//! Creature — Zombie, 0/0
//!
//! This creature enters with X +1/+1 counters on it, where X is the number of creature cards in all
//! graveyards.
//! {2}{B}, Remove a +1/+1 counter from this creature: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrakestownForgotten
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::CREATURE),
            )),
        ))
        .where_x(),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
