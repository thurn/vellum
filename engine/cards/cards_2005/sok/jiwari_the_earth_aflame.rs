// Generated from the card store by `just card header`: notes go below the end marker.
//! Jiwari, the Earth Aflame {3}{R}{R}
//! Legendary Creature — Spirit, 3/3
//!
//! {X}{R}, {T}: Jiwari deals X damage to target creature without flying.
//! Channel — {X}{R}{R}{R}, Discard this card: It deals X damage to each creature without flying.
// End of the generated card header.
// Provisional (unread 475062647766, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JiwariTheEarthAflame
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            }),
        Ability::channel(mana("{X}{R}{R}{R}")).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::X,
        }),
    ])
    .card();
