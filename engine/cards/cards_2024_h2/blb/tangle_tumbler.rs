// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangle Tumbler {3}
//! Artifact — Vehicle, 6/6
//!
//! Vigilance
//! {3}, {T}: Put a +1/+1 counter on target creature.
//! Tap two untapped tokens you control: This Vehicle becomes an artifact creature until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// "Becomes an artifact creature": both types, so that a permanent that has stopped being an
// artifact by the time the ability resolves becomes one again.
const ARTIFACT_CREATURE: Types = Types::ARTIFACT.union(Types::CREATURE);

pub static CARD: CardDef = Printed::TangleTumbler
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::part(&CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[Filter::Token, yours()]),
                other: false,
                measure: Measure::Count(2),
            },
        )))
        .effect(&modify(
            this(),
            &[Modification::AddTypes(ARTIFACT_CREATURE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
