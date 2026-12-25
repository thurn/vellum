// Generated from the card store by `just card header`: notes go below the end marker.
//! Salvation Engine {4}{W}
//! Artifact — Vehicle, 6/10
//!
//! Other artifact creatures you control get +2/+2.
//! Whenever this Vehicle attacks, return up to one target artifact card from your graveyard to the
//! battlefield.
//! Crew 6
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SalvationEngine
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::crew(6),
    ])
    .card();
