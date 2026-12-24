// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghitu Amplifier {1}{R}
//! Creature — Human Wizard, 1/2
//!
//! Kicker {2}{U} (You may pay an additional {2}{U} as you cast this spell.)
//! When this creature enters, if it was kicked, return target creature an opponent controls to its
//! owner's hand.
//! Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 9630d1bfea95, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::GhituAmplifier
        .abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .only_if(&Condition::Paid(CastingKind::Kicker))
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ))
                .effect(&return_to_hand(target())),
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
            ),
        ])
        .casting(&[CastingOption::Kicker {
            cost: mana("{2}{U}"),
            min_x: 0,
            parts: &[],
        }])
        .card();
