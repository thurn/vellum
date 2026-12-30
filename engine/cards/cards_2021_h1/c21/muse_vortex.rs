// Generated from the card store by `just card header`: notes go below the end marker.
//! Muse Vortex {X}{U}{U}
//! Sorcery
//!
//! Exile the top X cards of your library. You may cast an instant or sorcery spell with mana value
//! X or less from among them without paying its mana cost. Then put the exiled instant and sorcery
//! cards that weren't cast this way into your hand and the rest on the bottom of your library in a
//! random order.
// End of the generated card header.

use crate::prelude::*;

const EXILED: Objects = Objects::ExiledThisWay;

pub static CARD: CardDef = Printed::MuseVortex
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library_amount(&Players::You, &Amount::X)),
        may_cast_free(
            you(),
            matching(
                &EXILED,
                Filter::All(&[instant_or_sorcery(), mana_value_at_most_x()]),
            ),
        ),
        return_to_hand(matching(&EXILED, instant_or_sorcery())),
        put_into_library(EXILED, LibraryPosition::BottomRandom),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VORTEX: &str = Card::MuseVortex;
    const OUST: &str = Prop::Sorcery;
    const COUNTER: &str = Prop::Instant;
    const BEARS: &str = Prop::GreenCreature;
    const WOLF: &str = Prop::GreenWhiteCreature;
    const ISLANDS: [&str; 5] = [Card::Island; 5];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Muse Vortex casts one, keeps the other instants and bottoms the rest")
            .battlefield(P0, &ISLANDS)
            .hand(P0, &[VORTEX])
            .library(P0, &[OUST, COUNTER, BEARS, Card::Forest])
            .battlefield(P1, &[WOLF])
            .actions(&[
                ME.casts(VORTEX),
                ME.x(3),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, OUST),
                ME.targets(WOLF),
                Resolve,
                ME.has(Zone::Hand, COUNTER, 1),
                ME.has(Zone::Graveyard, OUST, 1),
                ME.has(Zone::Library, BEARS, 1),
                ME.has_cards(Zone::Exile, 0),
            ]),
        Scenario::new("Declining Muse Vortex keeps every instant and sorcery")
            .battlefield(P0, &ISLANDS)
            .hand(P0, &[VORTEX])
            .library(P0, &[OUST, COUNTER, BEARS, Card::Forest])
            .battlefield(P1, &[WOLF])
            .actions(&[
                ME.casts(VORTEX),
                ME.x(3),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.has_cards(Zone::Hand, 2),
                ME.has(Zone::Library, BEARS, 1),
                ME.has_cards(Zone::Exile, 0),
                THEM.controls(WOLF, 1),
            ]),
    ];
}
