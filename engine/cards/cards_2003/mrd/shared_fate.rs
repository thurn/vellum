// Generated from the card store by `just card header`: notes go below the end marker.
//! Shared Fate {4}{U}
//! Enchantment
//!
//! If a player would draw a card, that player exiles the top card of one of their opponents'
//! libraries face down instead.
//! Each player may look at cards they exiled with this enchantment, and they may play lands and
//! cast spells from among those cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SharedFate
    .abilities(&[
        Ability::replacing(&Replacement::draws(Players::EachPlayer)).effect(&Effect::Keyword(
            &exile_opponent_top_face_down(that_player()),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PlayOwnExiledWithThis,
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FATE: &str = Card::SharedFate;
    const FOREST: &str = Card::Forest;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Shared Fate has each player play the cards they exiled from the other")
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[FATE])
            .library(P0, &[SWAMP; 4])
            .library(P1, &[FOREST; 4])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Library, 4),
                THEM.has_cards(Zone::Library, 3),
                ME.plays(FOREST),
                ME.controls(FOREST, 1),
                advance_to(4, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Library, 3),
                THEM.plays(SWAMP),
                THEM.controls(SWAMP, 1),
            ]),
        Scenario::new("Shared Fate lets a player cast the spell card they exiled")
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[FATE, FOREST, FOREST])
            .library(P0, &[SWAMP; 2])
            .library(P1, &[Prop::GreenCreature; 2])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
        // A ruling: "You can't draw cards from your own library, even if all your opponents'
        // libraries are empty."
        Scenario::new("Shared Fate replaces a draw though the opponent's library is empty")
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[FATE])
            .library(P0, &[SWAMP; 2])
            .library(P1, &[])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Library, 2),
            ]),
        Scenario::new("Shared Fate asks which opponent's top card to exile")
            .seats(3)
            .at(4, P0, TurnStep::Upkeep)
            .battlefield(P0, &[FATE])
            .library(P0, &[SWAMP; 2])
            .library(P1, &[FOREST; 2])
            .library(P2, &[Card::Plains; 2])
            .actions(&[
                ME.chooses_player(Player(P2)),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.has_cards(Zone::Library, 2),
                ME.plays(Card::Plains),
                ME.controls(Card::Plains, 1),
            ]),
    ];
}
