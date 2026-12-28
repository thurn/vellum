// Generated from the card store by `just card header`: notes go below the end marker.
//! Super Combo {1}{G}
//! Sorcery
//!
//! Replicate {2} (When you cast this spell, copy it for each time you paid its replicate cost. You
//! may choose new targets for the copies.)
//! Target creature you control deals damage equal to its power to target creature an opponent
//! controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuperCombo
    .casting(&[CastingOption::Replicate {
        cost: mana("{2}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ])
            .effect(&damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
