// Generated from the card store by `just card header`: notes go below the end marker.
//! Enterprise NX-01 {3}{U}
//! Legendary Artifact — Spacecraft, 4/3
//!
//! When Enterprise NX-01 enters, tap target creature an opponent controls and put a stun counter on
//! it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
//! 6+ | Flying, vigilance
// End of the generated card header.
// Provisional (unread cc6657a3f308, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnterpriseNx01
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<6>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
