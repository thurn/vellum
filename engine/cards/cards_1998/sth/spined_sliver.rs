// Generated from the card store by `just card header`: notes go below the end marker.
//! Spined Sliver {R}{G}
//! Creature — Sliver, 2/2
//!
//! Whenever a Sliver becomes blocked, that Sliver gets +1/+1 until end of turn for each creature
//! blocking it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinedSliver
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::BecomesBlocked { by: None },
                vellum_card::Subject::A(Filter::Subtype(Subtype::Sliver)),
            )
        },
    )
    .effect(&modify(
        that_card(),
        &[Modification::plus_pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &that_card()),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &that_card()),
            ]))),
        )],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
