// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashiok, Nightmare Weaver {1}{U}{B}
//! Legendary Planeswalker — Ashiok, loyalty 3
//!
//! +2: Exile the top three cards of target opponent's library.
//! −X: Put a creature card with mana value X exiled with Ashiok onto the battlefield under your
//! control. That creature is a Nightmare in addition to its other types.
//! −10: Exile all cards from all opponents' hands and graveyards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshiokNightmareWeaver
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::opponent())
            .effect(&exile_linked(top_of_library(&target_player(), 3))),
        Ability::activated(Cost::loyalty_x()).effect(&sequence(&[
            choose(
                you(),
                Objects::Matching(
                    &Objects::ExiledWithThis,
                    Filter::All(&[Filter::Types(Types::CREATURE), mana_value_is_x()]),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            put_onto_battlefield(&PutOnto {
                changed: &[Modification::AddSubtype(Subtype::Nightmare)],
                ..onto_battlefield_under(those(), Players::You)
            }),
        ])),
        Ability::activated(Cost::loyalty(-10)).effect(&exile_linked(Objects::And(
            &cards_in(Zone::Hand, &Players::EachOpponent, Filter::Any),
            &cards_in(Zone::Graveyard, &Players::EachOpponent, Filter::Any),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELVES: &str = Card::LlanowarElves;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ashiok brings back a creature card that its last ability exiled")
                .interaction(&[ELVES])
                .permanents(
                    P0,
                    &[Permanent::new(Card::AshiokNightmareWeaver)
                        .counters(CounterKind::Loyalty, 13)],
                )
                .library(P0, &[Card::Island; 3])
                .library(P1, &[Card::Island; 3])
                .graveyard(P1, &[ELVES])
                .actions(&[
                    ME.activates(Card::AshiokNightmareWeaver, 2),
                    Resolve,
                    ME.has_cards(Zone::Graveyard, 0),
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.activates(Card::AshiokNightmareWeaver, 1),
                    ME.x(1),
                    Resolve,
                    ME.picks(ELVES),
                    ME.controls(ELVES, 1),
                ]),
        ];
}
