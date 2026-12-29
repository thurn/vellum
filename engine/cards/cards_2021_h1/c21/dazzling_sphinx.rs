// Generated from the card store by `just card header`: notes go below the end marker.
//! Dazzling Sphinx {3}{U}{U}
//! Creature — Sphinx, 4/5
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player exiles cards from the top of
//! their library until they exile an instant or sorcery card. You may cast that card without paying
//! its mana cost. Then that player puts the exiled cards that weren't cast this way on the bottom
//! of their library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DazzlingSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::ExileUntil {
                player: that_player(),
                matching: ExileMatch::Card {
                    filter: Filter::AnyOf(&[
                        Filter::Types(Types::INSTANT),
                        Filter::Types(Types::SORCERY),
                    ]),
                    below: None,
                },
                when_found: &may_cast_free(you(), those()),
            },
            put_into_library(those(), LibraryPosition::BottomRandom),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::StopThen])
        .refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPHINX: &str = Card::DazzlingSphinx;
    const BOLT: &str = Card::LightningBolt;
    const DIVINATION: &str = Card::Divination;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dazzling Sphinx casts the instant and bottoms the cards skipped")
            .interaction(&[BOLT])
            .battlefield(P0, &[SPHINX])
            .library(P1, &[Card::Island, Card::Forest, BOLT, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SPHINX),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(13),
                THEM.has(Zone::Graveyard, BOLT, 1),
                THEM.has(Zone::Library, Card::Island, 1),
                THEM.has(Zone::Library, Card::Forest, 1),
                THEM.has(Zone::Library, Card::Swamp, 1),
            ]),
        Scenario::new("Dazzling Sphinx stops at a sorcery and offers its cast")
            .interaction(&[DIVINATION, BOLT])
            .battlefield(P0, &[SPHINX])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Forest, DIVINATION, BOLT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SPHINX),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, DIVINATION),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 2),
                THEM.has(Zone::Graveyard, DIVINATION, 1),
                THEM.has(Zone::Library, BOLT, 1),
                THEM.has(Zone::Library, Card::Forest, 1),
            ]),
        Scenario::new("Declining Dazzling Sphinx's cast puts every exiled card back")
            .interaction(&[BOLT])
            .battlefield(P0, &[SPHINX])
            .library(P1, &[Card::Island, Card::Forest, BOLT, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SPHINX),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                THEM.life(16),
                THEM.has(Zone::Library, BOLT, 1),
                THEM.has(Zone::Library, Card::Island, 1),
                THEM.has(Zone::Library, Card::Forest, 1),
                THEM.has(Zone::Exile, BOLT, 0),
            ]),
        Scenario::new("Dazzling Sphinx puts back a library with no instant or sorcery")
            .battlefield(P0, &[SPHINX])
            .library(P1, &[Card::Island, Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SPHINX),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.has(Zone::Library, Card::Island, 1),
                THEM.has(Zone::Library, Card::Forest, 1),
                THEM.has(Zone::Exile, Card::Island, 0),
            ]),
    ];
}
