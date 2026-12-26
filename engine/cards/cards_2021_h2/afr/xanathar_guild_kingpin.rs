// Generated from the card store by `just card header`: notes go below the end marker.
//! Xanathar, Guild Kingpin {4}{U}{B}
//! Legendary Creature — Beholder, 5/6
//!
//! At the beginning of your upkeep, choose target opponent. Until end of turn, that player can't
//! cast spells, you may look at the top card of their library any time, you may play the top card
//! of their library, and you may spend mana as though it were mana of any color to cast spells this
//! way.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XanatharGuildKingpin
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&PLAY_TOP_OF_THEIR_LIBRARY),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const XANATHAR: &str = Card::XanatharGuildKingpin;
    const BASE: Scenario = Scenario::setup()
        .at(2, P1, TurnStep::End)
        .battlefield(
            P0,
            &[
                XANATHAR,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .library(P0, &[Card::Island; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("play a land and cast a spell from the top of an opponent's library, for mana of any color")
            .library(P1, &[Card::Forest, Prop::Flier, Card::Swamp])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
                ME.casts(Prop::Flier),
                Resolve,
                ME.controls(Prop::Flier, 1),
                // The land play is used, so Swamp stays.
                THEM.library_top(&[Card::Swamp]),
            ]),
        BASE.titled("the opponent can't cast spells that turn")
            .interaction(&[Card::LightningBolt])
            .battlefield(P1, &[Card::Mountain; 2])
            .hand(P0, &[Prop::Vanilla])
            .hand(P1, &[Card::LightningBolt])
            .library(P1, &[Card::Swamp; 4])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                ME.passes(),
                // They may still cast it in response.
                THEM.deciding(DecisionKind::Priority, 2),
                THEM.passes(),
                advance_to(3, TurnStep::PrecombatMain),
                // They are not asked whether to respond to the next spell.
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
            ]),
        BASE.titled("a permission for one cast each turn from your own library is still unused")
            .interaction(&[Card::AssembleThePlayers])
            .battlefield(
                P0,
                &[
                    XANATHAR,
                    Card::AssembleThePlayers,
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                ],
            )
            .library(P0, &[Card::Island, Prop::Vanilla, Card::Island])
            .library(P1, &[Prop::GreenCreature, Card::Swamp])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("a library that both players share is the opponent's too")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[XANATHAR, Card::Island, Card::Island])
            .shared()
            .shared_library(&[Card::Island, Prop::Vanilla, Card::Swamp, Card::Swamp])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
