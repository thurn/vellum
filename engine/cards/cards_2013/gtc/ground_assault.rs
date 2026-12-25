// Generated from the card store by `just card header`: notes go below the end marker.
//! Ground Assault {R}{G}
//! Sorcery
//!
//! Ground Assault deals damage to target creature equal to the number of lands you control.
// End of the generated card header.
// Provisional (unread 2a78e6492a3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GroundAssault
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
