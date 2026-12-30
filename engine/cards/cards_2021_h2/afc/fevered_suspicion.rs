// Generated from the card store by `just card header`: notes go below the end marker.
//! Fevered Suspicion {6}{B}{R}
//! Sorcery
//!
//! Each opponent exiles cards from the top of their library until they exile a nonland card. You
//! may cast any number of spells from among those nonland cards without paying their mana costs.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::FeveredSuspicion
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            for_each_player(
                each_opponent(),
                &Effect::ExileUntil {
                    player: Players::ThatPlayer,
                    matching: ExileMatch::Card {
                        filter: NONLAND,
                        below: None,
                    },
                    when_found: &Effect::NOTHING,
                },
            ),
            may_cast_any_number_of_free(you(), matching(&Objects::ExiledThisWay, NONLAND)),
        ])),
        Ability::rebound(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SUSPICION: &str = Card::FeveredSuspicion;
    const BEARS: &str = Prop::GreenCreature;
    const WOLF: &str = Prop::GreenWhiteCreature;
    const LANDS: [&str; 8] = [
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Fevered Suspicion casts from each opponent's library")
            .seats(3)
            .battlefield(P0, &LANDS)
            .hand(P0, &[SUSPICION])
            .library(P1, &[Card::Forest, BEARS, Card::Island])
            .library(P2, &[WOLF, Card::Island])
            .actions(&[
                ME.casts(SUSPICION),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, WOLF),
                ME.chooses(DecisionKind::CastOffer, BEARS),
                Resolve,
                Resolve,
                ME.controls(BEARS, 1),
                ME.controls(WOLF, 1),
                THEM.has(Zone::Exile, Card::Forest, 1),
                ME.has(Zone::Exile, SUSPICION, 1),
            ]),
        Scenario::new("Cards that Fevered Suspicion does not cast stay exiled")
            .battlefield(P0, &LANDS)
            .hand(P0, &[SUSPICION])
            .library(P1, &[Card::Forest, BEARS, Card::Island])
            .actions(&[
                ME.casts(SUSPICION),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                THEM.has(Zone::Exile, Card::Forest, 1),
                THEM.has(Zone::Exile, BEARS, 1),
                THEM.has_cards(Zone::Exile, 2),
            ]),
    ];
}
