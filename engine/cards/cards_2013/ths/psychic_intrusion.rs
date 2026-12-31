// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Intrusion {3}{U}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from that player's graveyard or
//! hand and exile it. You may cast that card for as long as it remains exiled, and you may spend
//! mana as though it were mana of any color to cast that spell.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicIntrusion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                Objects::And(
                    &cards_in(Zone::Graveyard, &target_player(), nonland()),
                    &cards_in(Zone::Hand, &target_player(), nonland()),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.any_color(),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the exiled planeswalker is cast with any mana")
                .interaction(&["Elspeth, Sun's Champion"])
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &["Swamp", "Swamp", "Swamp", "Island", "Island", "Island"],
                )
                .hand(P0, &["Psychic Intrusion"])
                .library(P0, &[Card::Island; 10])
                .hand(P1, &["Elspeth, Sun's Champion"])
                .library(P1, &[Card::Island; 10])
                .actions(&[
                    Action::cast(P0, "Psychic Intrusion"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P0, "Elspeth, Sun's Champion"),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Psychic Intrusion"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: Some("Elspeth, Sun's Champion"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Elspeth, Sun's Champion",
                        count: 1,
                    }),
                ]),
        ];
}
