// Generated from the card store by `just card header`: notes go below the end marker.
//! Detonate {X}{R}
//! Sorcery
//!
//! Destroy target artifact with mana value X. It can't be regenerated. Detonate deals X damage to
//! that artifact's controller.
// End of the generated card header.
// Provisional (unread fc85c84701b2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Detonate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_is_x()]),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            Effect::DealDamage {
                to: Recipients::Players(controller_of(target())),
                amount: Amount::X,
            },
        ]))])
    .card();
