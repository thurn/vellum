// Generated from the card store by `just card header`: notes go below the end marker.
//! North Wind Avatar {2}{U}{U}{R}
//! Creature — Dragon Spirit Avatar, 5/5
//!
//! Flying
//! When this creature enters, if you cast it, you may put a card you own from outside the game into
//! your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NorthWindAvatar
    .keywords(Keywords::FLYING)
    .abilities(
        &[when_enters(&wish_into_hand_unrevealed()).only_if(&Condition::Cast(Objects::This))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AVATAR: &str = Card::NorthWindAvatar;
    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[AVATAR])
        .battlefield(
            P0,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Mountain,
            ],
        )
        .sideboard(P0, &[Prop::Sorcery]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("cast, it brings a card in from outside the game")
            .actions(&[
                ME.casts(AVATAR),
                Resolve,
                Resolve,
                ME.picks_up_to(Prop::Sorcery),
                ME.has(Zone::Hand, Prop::Sorcery, 1),
            ]),
        BASE.titled("the card may be left outside").actions(&[
            ME.casts(AVATAR),
            Resolve,
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Hand, Prop::Sorcery, 0),
        ]),
        BASE.titled("an empty sideboard gives nothing to choose")
            .sideboard(P0, &[])
            .actions(&[
                ME.casts(AVATAR),
                Resolve,
                Resolve,
                ME.has(Zone::Battlefield, AVATAR, 1),
                ME.has(Zone::Hand, Prop::Sorcery, 0),
            ]),
    ];
}
