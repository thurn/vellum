// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcum's Sleigh {1}
//! Artifact
//!
//! {2}, {T}: Target creature gains vigilance until end of turn. Activate only during combat and
//! only if defending player controls a snow land.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SNOW_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::SNOW),
]);

pub static CARD: CardDef = Printed::ArcumsSleigh
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .only_if(&Condition::All(&[
                Condition::During {
                    turn: None,
                    point: TurnPoint::Phase(TurnPhase::Combat),
                },
                Condition::Compare(
                    Amount::Count(&permanents_controlled_by(&DEFENDING_PLAYERS, SNOW_LAND)),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
            ]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
