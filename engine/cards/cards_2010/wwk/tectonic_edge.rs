// Generated from the card store by `just card header`: notes go below the end marker.
//! Tectonic Edge
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice this land: Destroy target nonbasic land. Activate only if an opponent
//! controls four or more lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TectonicEdge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .only_if(&Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .target(&TargetSpec::permanent(nonbasic_land()))
            .effect(&destroy(target())),
    ])
    .card();
