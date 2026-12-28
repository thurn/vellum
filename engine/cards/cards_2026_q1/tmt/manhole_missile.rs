// Generated from the card store by `just card header`: notes go below the end marker.
//! Manhole Missile {1}{R}
//! Instant
//!
//! Manhole Missile deals 3 damage to target creature. You may put a card from your hand on the
//! bottom of your library. If you do, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManholeMissile
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            may_choose(
                you(),
                cards_in(Zone::Hand, &Players::You, Filter::Any),
                Prompt::new(Purpose::PutOnBottom).most(1),
            ),
            put_into_library(those(), LibraryPosition::Bottom),
            if_then(Condition::Did, &draw(you(), 1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MISSILE: &str = Card::ManholeMissile;
    const MOUNTAIN: &str = Card::Mountain;
    const BEARS: &str = Card::GrizzlyBears;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("with no card put on the bottom, nothing is drawn")
            .hand(P0, &[MISSILE, FOREST])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[BEARS])
            .library(P0, &[MOUNTAIN])
            .actions(&[
                ME.casts(MISSILE),
                Resolve,
                ME.no(),
                ME.has(Zone::Hand, FOREST, 1),
                ME.has(Zone::Hand, MOUNTAIN, 0),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("a card put on the bottom draws the top card")
            .hand(P0, &[MISSILE, FOREST])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[BEARS])
            .library(P0, &[MOUNTAIN])
            .actions(&[
                ME.casts(MISSILE),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, MOUNTAIN, 1),
                ME.has(Zone::Hand, FOREST, 0),
                ME.library_top(&[FOREST]),
            ]),
        Scenario::new("with an empty library, the card put on the bottom is drawn again")
            .hand(P0, &[MISSILE, FOREST])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[BEARS])
            .library(P0, &[])
            .actions(&[
                ME.casts(MISSILE),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, FOREST, 1),
            ]),
    ];
}
