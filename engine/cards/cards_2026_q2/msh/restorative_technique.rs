// Generated from the card store by `just card header`: notes go below the end marker.
//! Restorative Technique {2}{G}
//! Sorcery
//!
//! Target player gains 2 life, then searches their library for a basic land card, puts it onto the
//! battlefield tapped, then shuffles. Put a +1/+1 counter on up to one target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestorativeTechnique
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
        ])
        .effect(&sequence(&[
            gain_life(target_player(), 2),
            search(
                target_player(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
            add_counters(nth_target(1), CounterKind::PlusOne, 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
