// Generated from the card store by `just card header`: notes go below the end marker.
//! Uba Mask {4}
//! Artifact
//!
//! If a player would draw a card, that player exiles that card face up instead.
//! Each player may play lands and cast spells from among cards they exiled with this artifact this
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UbaMask
    .abilities(&[
        Ability::replacing(&Replacement::draws(Players::EachPlayer))
            .effect(&exile_linked(top_of_library(&that_player(), 1))),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PlayOwnExiledThisTurn,
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASK: &str = Card::UbaMask;
    const FOREST: &str = Card::Forest;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        // Each player's draw is exiled, and only they may play it, on that turn alone: on turn 5
        // the main phase offers to pass or to play the new Forest, not the one from turn 3.
        Scenario::new("each player plays the cards they exiled with Uba Mask this turn")
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[MASK])
            .library(P0, &[FOREST; 4])
            .library(P1, &[SWAMP; 4])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Hand, 0),
                ME.has(Zone::Exile, FOREST, 1),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.has(Zone::Exile, SWAMP, 1),
                THEM.plays(SWAMP),
                THEM.controls(SWAMP, 1),
                advance_to(5, TurnStep::PrecombatMain),
                ME.has(Zone::Exile, FOREST, 2),
                ME.deciding(DecisionKind::Priority, 2),
                ME.plays(FOREST),
                ME.has(Zone::Exile, FOREST, 1),
            ]),
        Scenario::new("a spell card exiled with Uba Mask this turn may be cast")
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[MASK, FOREST, FOREST])
            .library(P0, &[Prop::GreenCreature; 2])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("Uba Mask exiles a modal double-faced card, which may be played from exile")
            .interaction(&[Card::ValkiGodOfLies])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::UbaMask])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Swamp, Card::Swamp])
            .library(
                P1,
                &[
                    Card::ValkiGodOfLies,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::ValkiGodOfLies),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::ValkiGodOfLies),
                    count: 1,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P1,
                    zone: Zone::Exile,
                    card: Card::ValkiGodOfLies,
                    available: true,
                }),
                Action::pass(P1),
                Action::cast(P1, Card::ValkiGodOfLies),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::ValkiGodOfLies,
                    count: 1,
                }),
            ]),
    ];
}
