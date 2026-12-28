// Generated from the card store by `just card header`: notes go below the end marker.
//! Animal Magnetism {4}{G}
//! Sorcery
//!
//! Reveal the top five cards of your library. An opponent chooses a creature card from among them.
//! Put that card onto the battlefield and the rest into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOP_FIVE: Objects = top_of_library(&Players::You, 5);
const TOP: Objects = top_of_library(&Players::You, 1);

pub static CARD: CardDef = Printed::AnimalMagnetism
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(TOP_FIVE),
        choose(
            each_opponent(),
            matching(&TOP_FIVE, creature()),
            Prompt::new(Purpose::Choose).most(1),
        ),
        // The rest go first, which leaves the chosen card on top of the library. A card
        // that can't enter the battlefield stays there.
        if_else(
            Condition::Did,
            &sequence(&[
                put_into_graveyard(except_those(&TOP_FIVE)),
                put_onto_battlefield(&onto_battlefield(TOP)),
            ]),
            &put_into_graveyard(TOP_FIVE),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGNETISM: &str = Card::AnimalMagnetism;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Animal Magnetism puts the creature onto the battlefield and bins the rest")
            .battlefield(P0, &[Card::Forest; 5])
            .hand(P0, &[MAGNETISM])
            .library(
                P0,
                &[
                    Card::Island,
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(MAGNETISM),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Card::Island, 4),
                ME.library_top(&[Card::Swamp]),
            ]),
        // The creature card can't leave the library, so it stays and the other four go.
        Scenario::new("Animal Magnetism leaves a creature Grafdigger's Cage stops in the library")
            .interaction(&[Card::GrafdiggersCage])
            .battlefield(P0, &[Card::Forest; 5])
            .battlefield(P1, &[Card::GrafdiggersCage])
            .hand(P0, &[MAGNETISM])
            .library(
                P0,
                &[
                    Card::Island,
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(MAGNETISM),
                Resolve,
                ME.has(Zone::Graveyard, Card::Island, 4),
                ME.library_top(&[Prop::Vanilla, Card::Swamp]),
            ]),
    ];
}
