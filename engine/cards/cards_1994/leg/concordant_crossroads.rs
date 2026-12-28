// Generated from the card store by `just card header`: notes go below the end marker.
//! Concordant Crossroads {G}
//! World Enchantment
//!
//! All creatures have haste.
// End of the generated card header.
// Provisional (unread b3c1425ca6bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConcordantCrossroads
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CROSSROADS: &str = Card::ConcordantCrossroads;
    const SPHERE: &str = Card::GravitySphere;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "A newer world enchantment puts an opponent's Concordant Crossroads away",
            )
            .interaction(&[SPHERE])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[CROSSROADS])
            .hand(P0, &[SPHERE])
            .actions(&[
                ME.casts(SPHERE),
                Resolve,
                ME.controls(SPHERE, 1),
                THEM.controls(CROSSROADS, 0),
                THEM.has(Zone::Graveyard, CROSSROADS, 1),
            ]),
        ];
}
