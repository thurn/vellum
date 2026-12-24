// Generated from the card store by `just card header`: notes go below the end marker.
//! Takeno's Cavalry {3}{W}
//! Creature — Human Samurai Archer, 1/1
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! {T}: This creature deals 1 damage to target attacking or blocking Spirit.
// End of the generated card header.
// Provisional (unread 85739dca537e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TakenosCavalry
    .abilities(&[
        Ability::bushido(1),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Spirit),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .card();
