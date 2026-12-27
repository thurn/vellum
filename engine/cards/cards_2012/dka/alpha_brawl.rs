// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpha Brawl {6}{R}{R}
//! Sorcery
//!
//! Target creature an opponent controls deals damage equal to its power to each other creature that
//! player controls, then each of those creatures deals damage equal to its power to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other creature that player controls".
const OTHERS: Objects = permanents_controlled_by(
    &Players::ControllerOf(target()),
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::OneOf(&target())),
    ]),
);

pub static CARD: CardDef = Printed::AlphaBrawl
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            damage_from(
                target(),
                &Recipients::Permanents(OTHERS),
                Amount::Power(target()),
            ),
            damage_from(
                OTHERS,
                &Recipients::Permanents(target()),
                Amount::Power(OTHERS),
            ),
        ]))])
    .card();
