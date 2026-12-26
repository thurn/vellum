// Generated from the card store by `just card header`: notes go below the end marker.
//! Mu Yanling, Celestial Wind {4}{U}{U}
//! Legendary Planeswalker — Yanling, loyalty 5
//!
//! +1: Until your next turn, up to one target creature gets -5/-0.
//! −3: Return up to two target creatures to their owners' hands.
//! −7: Creatures you control with flying get +5/+5 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuYanlingCelestialWind
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-5, 0)],
                Duration::UntilYourNextTurn,
            )),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::loyalty(-7)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::FLYING),
            ])),
            &[Modification::ModifyPt(5, 5)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).with_duration_first()])
    .card();
