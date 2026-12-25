// Generated from the card store by `just card header`: notes go below the end marker.
//! Calming Verse {3}{G}
//! Sorcery
//!
//! Destroy all enchantments you don't control. Then if you control an untapped land, destroy all
//! enchantments you control.
// End of the generated card header.
// Provisional (unread 82a7b04021bb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalmingVerse
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::StopThen])
        .effect(&sequence(&[
            destroy(permanents(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Not(&Filter::Whose(&Players::You)),
            ]))),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Not(&Filter::Tapped),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &destroy(permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]))),
            ),
        ]))])
    .card();
