// Generated from the card store by `just card header`: notes go below the end marker.
//! Talara's Bane {1}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a green or white creature card from it. You gain
//! life equal to that creature card's toughness, then that player discards that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GAIN_AND_DISCARD: Effect = Effect::Sequence(&[
    Effect::GainLife {
        player: you(),
        amount: Amount::Toughness(Objects::Each),
    },
    discard_cards(Objects::Each),
]);

pub static CARD: CardDef = Printed::TalarasBane
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::All(&[
                        creature(),
                        Filter::AnyOf(&[
                            Filter::Colors(Colors::GREEN),
                            Filter::Colors(Colors::WHITE),
                        ]),
                    ]),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            // Gaining life replaces what "those" names, so the chosen card is named as each of them.
            for_each_object(those(), &GAIN_AND_DISCARD),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BANE: &str = Card::TalarasBane;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Talara's Bane discards the chosen one of two creature cards")
                .interaction(&[Card::SavannahLions])
                .hand(P0, &[BANE])
                .hand(P1, &[Card::SavannahLions, Card::GrizzlyBears])
                .battlefield(P0, &[Card::Swamp; 2])
                .actions(&[
                    ME.casts(BANE),
                    Resolve,
                    ME.picks(Card::GrizzlyBears),
                    ME.life(22),
                    THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                    THEM.has(Zone::Hand, Card::SavannahLions, 1),
                ]),
        ];
}
