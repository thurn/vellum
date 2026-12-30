// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Web {3}
//! Artifact
//!
//! Whenever a land an opponent controls is tapped for mana, tap all lands that player controls that
//! could produce any type of mana that land could produce.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SharedQuality, Subject};

static TYPE_OF_MANA: &[SharedQuality] = &[SharedQuality::ManaCouldProduce];

pub static CARD: CardDef = Printed::ManaWeb
    .abilities(&[Ability::triggered(&Trigger::tapped_for_mana(
        Subject::A(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::EachOpponent),
        ])),
        Players::EachPlayer,
    ))
    .effect(&Effect::Tap(permanents_controlled_by(
        // Whoever tapped it, though the land may have changed hands since.
        &Players::ThatPlayer,
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::SharesOneOf(&TYPE_OF_MANA, &Objects::TriggeredOn),
        ]),
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WEB: &str = Card::ManaWeb;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // City of Brass could produce red too, whatever its own cost or trigger says.
        Scenario::new("Mana Web taps the lands that could produce the same type of mana")
            .interaction(&[Card::CityOfBrass, BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[WEB])
            .battlefield(
                P1,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::CityOfBrass,
                ],
            )
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                stack(2),
                Resolve,
                THEM.tapped(Card::Mountain, 2),
                THEM.tapped(Card::CityOfBrass, 1),
                THEM.tapped(Card::Island, 0),
            ]),
        Scenario::new("Mana Web leaves its controller's lands alone")
            .interaction(&[BOLT])
            .battlefield(P0, &[WEB, Card::Mountain, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                ME.tapped(Card::Mountain, 1),
            ]),
    ];
}
