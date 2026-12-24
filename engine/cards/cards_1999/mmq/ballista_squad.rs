// Generated from the card store by `just card header`: notes go below the end marker.
//! Ballista Squad {3}{W}
//! Creature — Human Rebel, 2/2
//!
//! {X}{W}, {T}: This creature deals X damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 612ca1d837c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BallistaSquad
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            }),
    ])
    .card();
