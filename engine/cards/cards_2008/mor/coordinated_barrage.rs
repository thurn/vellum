// Generated from the card store by `just card header`: notes go below the end marker.
//! Coordinated Barrage {W}
//! Instant
//!
//! Choose a creature type. Coordinated Barrage deals damage to target attacking or blocking
//! creature equal to the number of permanents you control of the chosen type.
// End of the generated card header.
// Provisional (unread 960435c9a465, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoordinatedBarrage
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]))),
            },
        ]))])
    .card();
