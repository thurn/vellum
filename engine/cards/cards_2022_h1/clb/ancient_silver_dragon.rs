// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Silver Dragon {6}{U}{U}
//! Creature — Elder Dragon, 8/8
//!
//! Flying
//! Whenever this creature deals combat damage to a player, roll a d20. Draw cards equal to the
//! result. You have no maximum hand size for the rest of the game.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ROLL_AND_DRAW: Effect = Effect::each_rolls_d(
    Players::You,
    20,
    &[
        Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
                when: When::AsUsual,
            },
            Duration::Indefinite,
        ),
    ],
);

pub static CARD: CardDef = Printed::AncientSilverDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&ROLL_AND_DRAW),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRAGON: &str = Card::AncientSilverDragon;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The cards drawn for the roll are kept through cleanup")
            .rolls(&[9])
            .battlefield(P0, &[DRAGON])
            .library(P0, &[Card::Island; 12])
            .actions(&[
                ME.attacks_with(DRAGON),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.life(12),
                ME.has_cards(Zone::Hand, 9),
                advance_to(2, TurnStep::Upkeep),
                ME.has_cards(Zone::Hand, 9),
            ]),
        Scenario::new("With Pixie Guide only the higher roll draws cards")
            .interaction(&[Card::PixieGuide])
            .rolls(&[5, 2])
            .battlefield(P0, &[DRAGON, Card::PixieGuide])
            .library(P0, &[Card::Island; 12])
            .actions(&[
                ME.attacks_with(DRAGON),
                ME.done_attacking(),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.has_cards(Zone::Hand, 5),
            ]),
        Scenario::new("Two Silver Dragons roll separately for their triggers")
            .rolls(&[2, 3])
            .battlefield(P0, &[DRAGON, DRAGON])
            .library(P0, &[Card::Island; 12])
            .actions(&[
                ME.attacks_with(DRAGON),
                ME.attacks_with(DRAGON),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                Resolve,
                ME.has_cards(Zone::Hand, 5),
            ]),
    ];
}
