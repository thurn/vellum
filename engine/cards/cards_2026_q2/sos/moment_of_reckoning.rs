// Generated from the card store by `just card header`: notes go below the end marker.
//! Moment of Reckoning {3}{W}{W}{B}{B}
//! Sorcery
//!
//! Choose up to four. You may choose the same mode more than once.
//! • Destroy target nonland permanent.
//! • Return target nonland permanent card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::MomentOfReckoning
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::range(0, 4),
            &[
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::one(TargetKind::Permanent, NONLAND)],
                ),
                Mode::new(
                    &return_to_battlefield(target()),
                    &[TargetSpec::one(
                        TargetKind::GraveyardCard,
                        Filter::All(&[
                            Filter::Types(Types::PERMANENT),
                            NONLAND,
                            Filter::Whose(&Players::You),
                        ]),
                    )],
                ),
            ],
        )
        .repeating(),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LANDS: &[&str] = &[
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    const fn mode(n: u64) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n })
    }

    const fn board(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[Card::MomentOfReckoning])
            .battlefield(P0, LANDS)
    }

    pub const SCENARIOS: &[Scenario] = &[
        board("Destroy two permanents and return two permanent cards")
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .graveyard(P0, &[Prop::GreenCreature, Prop::Equipment])
            .actions(&[
                ME.casts(Card::MomentOfReckoning),
                mode(1),
                mode(0),
                mode(1),
                mode(0),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::Flier),
                ME.targets(Prop::GreenCreature),
                ME.targets(Prop::Equipment),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                ME.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::Equipment, 1),
            ]),
        board("The same permanent and the same card are named twice")
            .battlefield(P1, &[Prop::Vanilla])
            .graveyard(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Card::MomentOfReckoning),
                mode(0),
                mode(0),
                mode(1),
                mode(1),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.controls(Prop::GreenCreature, 1),
            ]),
        board("A target that leaves in response does not stop the others")
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[Card::MomentOfReckoning, Prop::Removal])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .graveyard(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Card::MomentOfReckoning),
                mode(0),
                mode(0),
                mode(1),
                ME.answers(DecisionKind::Mode, Pick::Pass),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::Flier),
                ME.casts(Prop::Removal),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                ME.controls(Prop::GreenCreature, 1),
            ]),
        board("It is cast with no mode and does nothing")
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::MomentOfReckoning),
                ME.answers(DecisionKind::Mode, Pick::Pass),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Card::MomentOfReckoning, 1),
            ]),
    ];
}
