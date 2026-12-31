// Generated from the card store by `just card header`: notes go below the end marker.
//! Glyph of Life {W}
//! Instant
//!
//! Choose target Wall creature. Whenever that creature is dealt damage by an attacking creature
//! this turn, you gain that much life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::GlyphOfLife
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Wall),
            ])))
            .effect(&delay_with(1, target())),
        // "That creature" is the one the spell targeted.
        Ability::triggered(
            &const {
                Trigger::is_dealt_damage_by_each_source(Subject::Carried(Filter::Any), false)
                    .dealt_by(&Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Attacking,
                    ]))
                    .until(Duration::EndOfTurn)
            },
        )
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
