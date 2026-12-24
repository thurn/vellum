// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthrumbler {4}{G}
//! Artifact — Vehicle, 7/6
//!
//! Vigilance, trample
//! Exile an artifact or creature card from your graveyard: This Vehicle becomes an artifact
//! creature until end of turn.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Earthrumbler
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::exile(
            1,
            Zone::Graveyard,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        )]))
        .effect(&modify(
            this(),
            &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::crew(3),
    ])
    .card();
