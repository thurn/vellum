// Generated from the card store by `just card header`: notes go below the end marker.
//! Overlaid Terrain {2}{G}{G}
//! Enchantment
//!
//! As this enchantment enters, sacrifice all lands you control.
//! Lands you control have "{T}: Add two mana of any one color."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverlaidTerrain
    .abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::Also)).effect(&sacrifice(
            permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TERRAIN: &str = Card::OverlaidTerrain;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "every land you control is sacrificed as it enters, and no other player's",
    )
    .battlefield(P0, &[Card::Forest; 4])
    .battlefield(P1, &[Card::Forest])
    .hand(P0, &[TERRAIN])
    .actions(&[
        ME.casts(TERRAIN),
        Resolve,
        ME.controls(TERRAIN, 1),
        ME.has(Zone::Battlefield, Card::Forest, 0),
        ME.has(Zone::Graveyard, Card::Forest, 4),
        THEM.controls(Card::Forest, 1),
    ])];
}
