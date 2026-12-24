// Generated from the card store by `just card header`: notes go below the end marker.
//! Devastate {3}{R}{R}
//! Sorcery
//!
//! Destroy target land. Devastate deals 1 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread 958a8e32684b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Devastate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::DealDamage {
                to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(1),
            },
        ]))])
    .card();
