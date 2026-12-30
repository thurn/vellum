// Generated from the card store by `just card header`: notes go below the end marker.
//! Bring to Light {3}{G}{U}
//! Sorcery
//!
//! Converge — Search your library for a creature, instant, or sorcery card with mana value less
//! than or equal to the number of colors of mana spent to cast this spell, exile that card, then
//! shuffle. You may cast that card without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUND_FILTER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE.union(Types::INSTANT).union(Types::SORCERY)),
    Filter::Stat {
        stat: Stat::ManaValue,
        cmp: Comparison::AtMost,
        value: StatValue::Amount(&Amount::Paid(PaidAmount::ColorsSpent)),
    },
]);

pub static CARD: CardDef = Printed::BringToLight
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), FOUND_FILTER, Found::Exile),
        Effect::MayCast {
            player: you(),
            card: Objects::Those,
            terms: &CastTerms::FREE,
            free_below: None,
            copy: false,
            face: CastFace::Up,
            within_x: false,
            any_number: false,
            instead: None,
        },
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LIGHT: &str = Card::BringToLight;
    const BEARS: &str = Card::GrizzlyBears;
    const ENDLESS: &str = Card::EndlessOne;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Bring to Light with two colors exiles and casts a 2-mana creature")
            .hand(P0, &[LIGHT])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Island,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                ],
            )
            .library(P0, &[BEARS, Card::Forest])
            .actions(&[
                ME.casts(LIGHT),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.chooses(DecisionKind::CastOffer, BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                ME.has(Zone::Exile, BEARS, 0),
            ]),
        Scenario::new("Bring to Light may fail to find a matching card")
            .hand(P0, &[LIGHT])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Island,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                ],
            )
            .library(P0, &[BEARS, Card::Forest])
            .actions(&[
                ME.casts(LIGHT),
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Library, BEARS, 1),
                ME.has(Zone::Exile, BEARS, 0),
            ]),
        Scenario::new("Bring to Light declined free cast leaves the card in exile")
            .hand(P0, &[LIGHT])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Island,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                ],
            )
            .library(P0, &[BEARS, Card::Forest])
            .actions(&[
                ME.casts(LIGHT),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.has(Zone::Exile, BEARS, 1),
                ME.controls(BEARS, 0),
            ]),
        Scenario::new("Bring to Light casting an X spell forces X to be zero")
            .interaction(&[ENDLESS])
            .hand(P0, &[LIGHT])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Island,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                ],
            )
            .library(P0, &[ENDLESS, Card::Forest])
            .actions(&[
                ME.casts(LIGHT),
                Resolve,
                ME.picks_up_to(ENDLESS),
                ME.chooses(DecisionKind::CastOffer, ENDLESS),
                Resolve,
                ME.has(Zone::Graveyard, ENDLESS, 1),
                ME.controls(ENDLESS, 0),
            ]),
        Scenario::new("Bring to Light exiles a spell with no legal target and cannot cast it")
            .interaction(&[Card::Cancel])
            .hand(P0, &[LIGHT])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Island,
                    Card::Plains,
                    Card::Forest,
                    Card::Island,
                ],
            )
            .library(P0, &[Card::Cancel, Card::Forest])
            .actions(&[
                ME.casts(LIGHT),
                Resolve,
                ME.picks_up_to(Card::Cancel),
                ME.has(Zone::Exile, Card::Cancel, 1),
            ]),
    ];
}
