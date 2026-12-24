// Generated from the card store by `just card header`: notes go below the end marker.
//! Tuvasa the Sunlit {G}{W}{U}
//! Legendary Creature — Merfolk Shaman, 1/1
//!
//! Tuvasa gets +1/+1 for each enchantment you control.
//! Whenever you cast your first enchantment spell each turn, draw a card.
// End of the generated card header.
// Provisional (unread 471e9c9247f3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TuvasaTheSunlit
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Types(Types::ENCHANTMENT))
                .numbered(CastNumber::ByCasterMatching(1)),
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
