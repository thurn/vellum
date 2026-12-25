// Generated from the card store by `just card header`: notes go below the end marker.
//! Dusk Rose Reliquary {W}
//! Artifact
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Ward {2}
//! When this artifact enters, exile target artifact or creature an opponent controls until this
//! artifact leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskRoseReliquary
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::ARTIFACT.union(Types::CREATURE),
    ))])
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&exile_until_this_leaves(target())),
    ])
    .card();
