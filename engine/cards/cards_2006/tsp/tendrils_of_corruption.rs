// Generated from the card store by `just card header`: notes go below the end marker.
//! Tendrils of Corruption {3}{B}
//! Instant
//!
//! Tendrils of Corruption deals X damage to target creature and you gain X life, where X is the
//! number of Swamps you control.
// End of the generated card header.
// Provisional (unread 817bf428407a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TendrilsOfCorruption
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                ]))),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
