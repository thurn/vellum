// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Is Irrelevant {6}{B}{B}
//! Enchantment
//!
//! Artifact creatures you control have indestructible.
//! At the beginning of your end step, assimilate target creature card from a graveyard. (Put it
//! onto the battlefield under your control with a +1/+1 counter. It's a Borg artifact creature and
//! loses all other creature types.)
// End of the generated card header.
// Provisional (no-oracle, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathIsIrrelevant
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                yours(),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::graveyard_card(creature()))
            .effect(&assimilate(target())),
    ])
    .card();
