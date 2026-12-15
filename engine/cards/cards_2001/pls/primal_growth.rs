// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Growth {2}{G}
//! Sorcery
//!
//! Kicker—Sacrifice a creature. (You may sacrifice a creature in addition to any other costs as you
//! cast this spell.)
//! Search your library for a basic land card, put that card onto the battlefield, then shuffle. If
//! this spell was kicked, instead search your library for up to two basic land cards, put them onto
//! the battlefield, then shuffle.
// End of the generated card header.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::PrimalGrowth
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::sacrifice(creature())],
    }])
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &Effect::Search {
            player: Players::You,
            filter: BASIC_LAND,
            count: Amount::Fixed(2),
            found: Found::OntoBattlefield,
        },
        &search(you(), BASIC_LAND, Found::OntoBattlefield),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GROWTH: &str = Card::PrimalGrowth;

    const KICKED: Action = Action::Cast {
        player: P0,
        card: GROWTH,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Primal Growth unkicked puts one basic land onto the battlefield untapped")
            .hand(P0, &[GROWTH])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                ME.casts(GROWTH),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.controls(Card::Plains, 1),
                ME.tapped(Card::Plains, 0),
                ME.controls(Card::Island, 0),
            ]),
        Scenario::new("Primal Growth kicked puts up to two basic lands onto the battlefield")
            .hand(P0, &[GROWTH])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                ],
            )
            .library(P0, &[Card::Plains, Card::Island, Card::Mountain])
            .actions(&[
                KICKED,
                ME.picks(Prop::Vanilla),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.picks_up_to(Card::Island),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.controls(Card::Plains, 1),
                ME.controls(Card::Island, 1),
                ME.tapped(Card::Plains, 0),
                ME.tapped(Card::Island, 0),
            ]),
        Scenario::new("Primal Growth cannot be kicked without a creature to sacrifice")
            .hand(P0, &[GROWTH])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                // Priority offers only Pass and the unkicked cast (2 candidates, not 3).
                Action::assert(Assertion::Decision {
                    player: P0,
                    kind: DecisionKind::Priority,
                    candidates: 2,
                }),
                ME.casts(GROWTH),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.controls(Card::Plains, 1),
            ]),
        Scenario::new("Primal Growth may find no basic lands when searching")
            .hand(P0, &[GROWTH])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                ME.casts(GROWTH),
                Resolve,
                ME.done_picking(),
                ME.controls(Card::Plains, 0),
                ME.controls(Card::Island, 0),
                ME.has_cards(Zone::Library, 2),
            ]),
        Scenario::new("A copy of kicked Primal Growth is also kicked")
            .interaction(&[Card::Fork])
            .hand(P0, &[GROWTH, Card::Fork])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Mountain,
                    Card::Mountain,
                    Prop::Vanilla,
                ],
            )
            .library(
                P0,
                &[Card::Plains, Card::Island, Card::Swamp, Card::Mountain],
            )
            .actions(&[
                KICKED,
                ME.casts(Card::Fork),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.picks_up_to(Card::Island),
                Resolve,
                ME.picks_up_to(Card::Swamp),
                ME.picks_up_to(Card::Mountain),
                ME.controls(Card::Plains, 1),
                ME.controls(Card::Island, 1),
                ME.controls(Card::Swamp, 1),
                ME.controls(Card::Mountain, 3),
            ]),
    ];
}
