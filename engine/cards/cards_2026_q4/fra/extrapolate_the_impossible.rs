// Generated from the card store by `just card header`: notes go below the end marker.
//! Extrapolate the Impossible {1}{B}
//! Sorcery
//!
//! You may reveal exactly two cards you own with different names from outside the game. An opponent
//! chooses one of them. You put that card into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtrapolateTheImpossible
    .abilities(&[Ability::spell().effect(&Effect::Bring(Bring::WishTwoDifferentOpponentChooses))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WISH: &str = Card::ExtrapolateTheImpossible;
    const THIRD: Player = Player(P2);
    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[WISH])
        .battlefield(P0, &[Card::Swamp, Card::Swamp])
        .sideboard(P0, &[Prop::Sorcery, Prop::Sorcery, Prop::Instant]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("the opponent chooses which of two cards comes in")
            .actions(&[
                ME.casts(WISH),
                Resolve,
                ME.picks_up_to(Prop::Sorcery),
                THEM.picks(Prop::Instant),
                ME.has(Zone::Hand, Prop::Instant, 1),
                ME.has(Zone::Hand, Prop::Sorcery, 0),
                ME.has(Zone::Graveyard, WISH, 1),
            ]),
        BASE.titled("with three names and two opponents the controller picks all three")
            .sideboard(P0, &[Prop::Sorcery, Prop::Instant, Prop::Vanilla])
            .seats(3)
            .actions(&[
                ME.casts(WISH),
                Resolve,
                ME.picks_up_to(Prop::Sorcery),
                ME.picks(Prop::Vanilla),
                ME.chooses_player(THIRD),
                THIRD.picks(Prop::Vanilla),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Prop::Sorcery, 0),
            ]),
        BASE.titled("decline to reveal").actions(&[
            ME.casts(WISH),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Hand, Prop::Sorcery, 0),
            ME.has(Zone::Hand, Prop::Instant, 0),
        ]),
        BASE.titled("two copies of one name are not two different names")
            .sideboard(P0, &[Prop::Sorcery, Prop::Sorcery])
            .actions(&[
                ME.casts(WISH),
                Resolve,
                ME.has(Zone::Hand, Prop::Sorcery, 0),
                ME.has(Zone::Graveyard, WISH, 1),
            ]),
    ];
}
