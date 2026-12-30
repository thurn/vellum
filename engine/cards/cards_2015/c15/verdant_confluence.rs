// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Confluence {4}{G}{G}
//! Sorcery
//!
//! Choose three. You may choose the same mode more than once.
//! • Put two +1/+1 counters on target creature.
//! • Return target permanent card from your graveyard to your hand.
//! • Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::VerdantConfluence
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(3),
            &[
                Mode::new(
                    &add_counters(target(), CounterKind::PlusOne, 2),
                    &[TargetSpec::creature()],
                ),
                Mode::new(
                    &return_to_hand(target()),
                    &[TargetSpec::one(
                        TargetKind::GraveyardCard,
                        Filter::All(&[
                            Filter::Types(Types::PERMANENT),
                            Filter::Whose(&Players::You),
                        ]),
                    )],
                ),
                Mode::new(
                    &search(
                        you(),
                        Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Supertypes(Supertypes::BASIC),
                        ]),
                        Found::OntoBattlefieldTapped,
                    ),
                    &[],
                ),
            ],
        )
        .repeating(),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("One of two counter targets gone leaves the other and the search")
                .hand(P0, &[Card::VerdantConfluence])
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Prop::Vanilla,
                        Prop::Flier,
                    ],
                )
                .library(P0, &[Card::Swamp, Card::Plains])
                .hand(P1, &[Prop::Removal])
                .battlefield(P1, &[Card::Island; 3])
                .actions(&[
                    ME.casts(Card::VerdantConfluence),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                    ME.targets(Prop::Vanilla),
                    ME.targets(Prop::Flier),
                    THEM.casts(Prop::Removal),
                    THEM.targets(Prop::Flier),
                    Resolve,
                    Resolve,
                    ME.picks_up_to(Card::Plains),
                    ME.has(Zone::Hand, Prop::Flier, 1),
                    ME.controls(Card::Plains, 1),
                ]),
        ];
}
