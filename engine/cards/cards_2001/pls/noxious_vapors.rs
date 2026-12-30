// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Vapors {1}{B}{B}
//! Sorcery
//!
//! Each player reveals their hand, chooses one card of each color from it, then discards all other
//! nonland cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COLORS: [Filter; 5] = [
    Filter::Colors(Colors::WHITE),
    Filter::Colors(Colors::BLUE),
    Filter::Colors(Colors::BLACK),
    Filter::Colors(Colors::RED),
    Filter::Colors(Colors::GREEN),
];

pub static CARD: CardDef = Printed::NoxiousVapors
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(hand_of(&Players::EachPlayer)),
        Effect::Choice(ChoiceEffect::EachPlayerChoosesOneOfEach {
            players: Players::EachPlayer,
            zone: Zone::Hand,
            among: &COLORS,
            prompt: Prompt::new(Purpose::Choose).most(1),
        }),
        discard_cards(Objects::ExceptThose(&cards_in(
            Zone::Hand,
            &Players::EachPlayer,
            nonland(),
        ))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Noxious Vapors leaves one card of each color and every land")
                .interaction(&[Card::LightningBolt, Card::LlanowarElves, Card::SolRing])
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
                .hand(P0, &[Card::NoxiousVapors])
                .hand(
                    P1,
                    &[
                        Card::GrizzlyBears,
                        Card::LlanowarElves,
                        Card::LightningBolt,
                        Card::SolRing,
                        Card::Mountain,
                    ],
                )
                .actions(&[
                    ME.casts(Card::NoxiousVapors),
                    Resolve,
                    THEM.picks(Card::GrizzlyBears),
                    THEM.has(Zone::Hand, Card::GrizzlyBears, 1),
                    THEM.has(Zone::Hand, Card::LightningBolt, 1),
                    THEM.has(Zone::Hand, Card::Mountain, 1),
                    THEM.has(Zone::Graveyard, Card::LlanowarElves, 1),
                    THEM.has(Zone::Graveyard, Card::SolRing, 1),
                ]),
        ];
}
