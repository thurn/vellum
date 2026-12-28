// Generated from the card store by `just card header`: notes go below the end marker.
//! Borg Queen, Perfection Manifest {4}{B}{B}
//! Legendary Artifact Creature — Borg Noble, 1/4
//!
//! Artifact creatures you control get +2/+0.
//! When Borg Queen enters, assimilate target creature card from an opponent's graveyard. (Put it
//! onto the battlefield under your control with a +1/+1 counter. It's a Borg artifact creature and
//! loses all other creature types.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorgQueenPerfectionManifest
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                yours(),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Owned(&Players::EachOpponent),
            ])))
            .effect(&assimilate(target())),
    ])
    .card();
