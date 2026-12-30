// Generated from the card store by `just card header`: notes go below the end marker.
//! Trazyn the Infinite {4}{B}{B}
//! Legendary Artifact Creature — Necron, 4/6
//!
//! Deathtouch
//! Prismatic Gallery — As long as Trazyn is on the battlefield, it has all activated abilities of
//! all artifact cards in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All artifact cards in your graveyard".
static LENT: Lent = Lent {
    from: LentFrom::Graveyards(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Owned(&Players::You),
    ])),
    which: Lends::Activated,
};

pub static CARD: CardDef = Printed::TrazynTheInfinite
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::Lend(&LENT)],
    })])
    .wordings(&[Wording::of(0).short_name()])
    .flavor_words(&[FlavorWord::new(0, "Prismatic Gallery")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRAZYN: &str = Card::TrazynTheInfinite;
    const ROD: &str = Card::RodOfRuin;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Trazyn taps to use a Rod of Ruin in its controller's graveyard")
            .interaction(&[ROD])
            .battlefield(P0, &[TRAZYN, Card::Swamp, Card::Swamp, Card::Swamp])
            .graveyard(P0, &[ROD])
            .actions(&[
                ME.activates_lent(TRAZYN, 0, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
            ]),
        Scenario::new("Trazyn has no ability of an artifact in an opponent's graveyard")
            .interaction(&[ROD])
            .hand(P0, &[Card::Swamp])
            .battlefield(P0, &[TRAZYN, Card::Swamp, Card::Swamp, Card::Swamp])
            .graveyard(P1, &[ROD])
            .actions(&[ME.can_activate(TRAZYN, false)]),
    ];
}
