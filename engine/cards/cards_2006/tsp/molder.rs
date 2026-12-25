// Generated from the card store by `just card header`: notes go below the end marker.
//! Molder {X}{G}
//! Instant
//!
//! Destroy target artifact or enchantment with mana value X. It can't be regenerated. You gain X
//! life.
// End of the generated card header.
// Provisional (unread 3a55bd50470d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Molder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
                mana_value_is_x(),
            ]),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::X,
            },
        ]))])
    .card();
