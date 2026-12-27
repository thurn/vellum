// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimian Specter {2}{B}{B}
//! Creature — Specter, 2/2
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player reveals their hand. You
//! choose a nonland card from it. Search that player's graveyard, hand, and library for all cards
//! with the same name as that card and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_PLAYER: Players = that_player();
const THAT_CARD: Objects = those();

pub static CARD: CardDef = Printed::ShimianSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            reveal(hand_of(&THAT_PLAYER)),
            choose(
                you(),
                cards_in(Zone::Hand, &THAT_PLAYER, nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            search_zones(
                you(),
                &THAT_PLAYER,
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::SameNameAs(&THAT_CARD),
                Found::ExileAll,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPECTER: &str = Card::ShimianSpecter;

    const VANILLA: &str = Prop::Vanilla;

    const fn hitting(name: &'static str, hand: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[SPECTER])
            .hand(P1, hand)
            .graveyard(P1, &[VANILLA])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island, VANILLA, Card::Island])
    }

    pub const SCENARIOS: &[Scenario] = &[
        hitting(
            "Shimian Specter must take the graveyard card only",
            &[VANILLA],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPECTER),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.done_picking(),
            THEM.has(Zone::Exile, VANILLA, 1),
            THEM.has(Zone::Graveyard, VANILLA, 0),
            THEM.has(Zone::Hand, VANILLA, 1),
            THEM.has(Zone::Library, VANILLA, 1),
        ]),
        hitting(
            "Shimian Specter takes the cards in all three zones",
            &[VANILLA],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPECTER),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.picks_up_to(VANILLA),
            ME.picks_up_to(VANILLA),
            THEM.has(Zone::Exile, VANILLA, 3),
        ]),
        hitting(
            "Shimian Specter finds no nonland card to name",
            &[Card::Island],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPECTER),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.has(Zone::Exile, VANILLA, 0),
            THEM.has(Zone::Graveyard, VANILLA, 1),
            THEM.has(Zone::Library, VANILLA, 1),
        ]),
    ];
}
