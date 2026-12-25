// Generated from the card store by `just card header`: notes go below the end marker.
//! Falthis, Shadowcat Familiar {2}{B}
//! Legendary Creature — Nightmare Cat, 2/2
//!
//! Commanders you control have menace and deathtouch.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread 77dcf45e4f50, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalthisShadowcatFamiliar
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Commander,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::MENACE.union(Keywords::DEATHTOUCH),
            )],
        }),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
