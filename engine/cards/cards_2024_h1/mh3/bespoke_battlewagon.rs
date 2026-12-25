// Generated from the card store by `just card header`: notes go below the end marker.
//! Bespoke Battlewagon {3}{U}
//! Artifact — Vehicle, 5/6
//!
//! {T}: You get {E}{E} (two energy counters).
//! {T}, Pay {E}{E}: Tap target creature.
//! {T}, Pay {E}{E}{E}: Draw a card.
//! Pay {E}{E}{E}{E}: This Vehicle becomes an artifact creature until end of turn.
//! Crew 4
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BespokeBattlewagon
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 2),
        ]))
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 3),
        ]))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            4,
        )]))
        .effect(&modify(
            this(),
            &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::crew(4),
    ])
    .card();
