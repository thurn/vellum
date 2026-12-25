// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirran Safehouse {3}
//! Artifact
//!
//! As long as this artifact is on the battlefield, it has all activated abilities of all land cards
//! in all graveyards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LENT: Lent = Lent {
    from: LentFrom::Graveyards(Filter::Types(Types::LAND)),
    which: Lends::Activated,
};

pub static CARD: CardDef = Printed::MirranSafehouse
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::Lend(&LENT)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAFEHOUSE: &str = Card::MirranSafehouse;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mirran Safehouse taps for green with a Forest in a graveyard")
                .interaction(&[Card::LlanowarElves])
                .battlefield(P0, &[SAFEHOUSE])
                .graveyard(P1, &[Card::Forest])
                .hand(P0, &[Card::LlanowarElves])
                .actions(&[
                    ME.casts(Card::LlanowarElves),
                    Resolve,
                    ME.controls(Card::LlanowarElves, 1),
                ]),
        ];
}
