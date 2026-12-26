// Generated from the card store by `just card header`: notes go below the end marker.
//! Allure of the Unknown {3}{B}{R}
//! Sorcery
//!
//! Reveal the top six cards of your library. An opponent exiles a nonland card from among them,
//! then you put the rest into your hand. That opponent may cast the exiled card without paying its
//! mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The six cards revealed.
const THEM: Objects = Objects::RevealedBy(&Players::You);

pub static CARD: CardDef = Printed::AllureOfTheUnknown
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(top_of_library(&Players::You, 6)),
        choose_value(you(), ChosenKind::Opponent),
        choose(
            Players::Chosen,
            matching(&THEM, nonland()),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Exile, Place::None),
        ),
        exile(those()),
        // The six less the one just exiled.
        return_to_hand(Objects::ExceptThose(&THEM)),
        may_cast_free(Players::Chosen, Objects::ExiledThisWay),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Allure of the Unknown lets an opponent exile and cast a nonland card")
            .hand(P0, &[Card::AllureOfTheUnknown])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .library(
                P0,
                &[
                    Card::Island,
                    Prop::Vanilla,
                    Prop::Artifact,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(Card::AllureOfTheUnknown),
                Resolve,
                THEM.picks(Prop::Vanilla),
                THEM.chooses(DecisionKind::CastOffer, Prop::Vanilla),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                ME.has(Zone::Hand, Card::Island, 4),
                ME.has(Zone::Hand, Prop::Artifact, 1),
            ]),
        Scenario::new("Allure of the Unknown leaves a declined card in exile")
            .hand(P0, &[Card::AllureOfTheUnknown])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .library(
                P0,
                &[
                    Card::Island,
                    Prop::Vanilla,
                    Prop::Artifact,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(Card::AllureOfTheUnknown),
                Resolve,
                THEM.picks(Prop::Artifact),
                THEM.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.has(Zone::Exile, Prop::Artifact, 1),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Card::Island, 4),
            ]),
        Scenario::new("Allure of the Unknown gives you six revealed lands")
            .hand(P0, &[Card::AllureOfTheUnknown])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .library(P0, &[Card::Island; 6])
            .actions(&[
                ME.casts(Card::AllureOfTheUnknown),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 6),
            ]),
    ];
}
