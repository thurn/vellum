// Generated from the card store by `just card header`: notes go below the end marker.
//! Harsh Sustenance {1}{W}{B}
//! Instant
//!
//! Harsh Sustenance deals X damage to any target and you gain X life, where X is the number of
//! creatures you control.
// End of the generated card header.
// Provisional (unread 0f893934066a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HarshSustenance
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
