// Generated from the card store by `just card header`: notes go below the end marker.
//! Belisarius Cawl {2}{W}{U}
//! Legendary Artifact Creature — Human, 2/4
//!
//! Ultima Founding — {T}, Tap two untapped artifacts you control: Create a 2/2 white Astartes
//! Warrior creature token with vigilance.
//! Master of Machines — {T}, Tap X untapped creatures you control: Look at the top X cards of your
//! library. You may reveal an artifact card from among them and put it into your hand. Put the rest
//! on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Belisarius Cawl
use vellum_card::cost::{Chosen, Measure};
static ASTARTES_WARRIOR: CardDef = Token::AstartesWarriorTokenW
    .keywords(Keywords::VIGILANCE)
    .card();

pub static CARD: CardDef = Printed::BelisariusCawl
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(2),
                },
            ),
        ]))
        .effect(&create_tokens(you(), &ASTARTES_WARRIOR, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::tap_x(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ]))
        .effect(&dig_looking(
            you(),
            Amount::X,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ARTIFACT))),
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Ultima Founding"),
        FlavorWord::new(1, "Master of Machines"),
    ])
    .card()
    .creating(&[&ASTARTES_WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAWL: &str = Card::BelisariusCawl;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Belisarius Cawl taps itself and two other artifacts for one Warrior")
            .battlefield(P0, &[CAWL, Prop::Artifact, Prop::Artifact])
            .actions(&[
                ME.activates(CAWL, 0),
                ME.tapped(CAWL, 1),
                ME.tapped(Prop::Artifact, 2),
                Resolve,
                ME.token_pt("Astartes Warrior Token", 2, 2),
            ]),
        Scenario::new("Belisarius Cawl can't tap itself for its own X")
            .battlefield(P0, &[CAWL, Prop::Vanilla])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                ME.activates(CAWL, 1),
                // X is 0 or 1.
                ME.deciding(DecisionKind::X, 2),
                ME.x(1),
                ME.tapped(CAWL, 1),
                ME.tapped(Prop::Vanilla, 1),
            ]),
        Scenario::new("Belisarius Cawl looks at a card for each other creature tapped")
            .battlefield(P0, &[CAWL, Prop::Vanilla, Prop::Vanilla])
            .library(P0, &[Card::Island, Prop::Artifact, Prop::Artifact])
            .actions(&[
                ME.activates(CAWL, 1),
                ME.x(2),
                ME.tapped(Prop::Vanilla, 2),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, Prop::Artifact, 1),
                ME.has_cards(Zone::Library, 2),
            ]),
    ];
}
