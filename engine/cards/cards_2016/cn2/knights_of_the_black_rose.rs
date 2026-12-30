// Generated from the card store by `just card header`: notes go below the end marker.
//! Knights of the Black Rose {3}{W}{B}
//! Creature — Human Knight, 4/4
//!
//! When this creature enters, you become the monarch.
//! Whenever an opponent becomes the monarch, if you were the monarch as the turn began, that player
//! loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightsOfTheBlackRose
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::takes(
            PlayerDesignation::Monarch,
            Players::EachOpponent,
        ))
        .only_if(&Condition::BeganAsMonarch(Players::You))
        .effect(&sequence(&[
            lose_life(Players::ThatPlayer, 2),
            gain_life(you(), 2),
        ])),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KNIGHTS: &str = Card::KnightsOfTheBlackRose;
    /// "{3}{R}, {T}, Sacrifice Denethor: Target player becomes the monarch. Denethor deals 3 damage
    /// to any target."
    const DENETHOR: &str = Card::DenethorStoneSeer;
    /// "When Garland enters, target opponent becomes the monarch."
    const GARLAND: &str = Card::GarlandRoyalKidnapper;
    const LANDS: &[&str] = &[
        Card::Plains,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Island,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        DENETHOR,
    ];

    const BASE: Scenario = Scenario::setup()
        .interaction(&[DENETHOR])
        .hand(P0, &[KNIGHTS])
        .battlefield(P0, LANDS)
        .library(P0, &[Card::Island; 6])
        .library(P1, &[Card::Island; 6]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("An opponent crowned on a turn you began as the monarch loses 2 life")
            .actions(&[
                ME.casts(KNIGHTS),
                Resolve,
                Resolve,
                ME.designation(PlayerDesignation::Monarch, true),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(DENETHOR, 1),
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                Resolve,
                THEM.designation(PlayerDesignation::Monarch, true),
                stack(1),
                Resolve,
                // 3 damage from Denethor, then 2 life.
                THEM.life(15),
                ME.life(22),
            ]),
        // There was no monarch as the turn began.
        BASE.titled("An opponent crowned on the turn you became the monarch loses nothing")
            .actions(&[
                ME.casts(KNIGHTS),
                Resolve,
                Resolve,
                ME.designation(PlayerDesignation::Monarch, true),
                ME.activates(DENETHOR, 1),
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                Resolve,
                THEM.designation(PlayerDesignation::Monarch, true),
                stack(0),
                THEM.life(17),
                ME.life(20),
            ]),
        // "The last ability of Knights of the Black Rose will trigger even if the most recent
        // monarch was another player, as long as you were monarch as the turn began."
        BASE.titled(
            "Each opponent crowned in one turn loses 2 life, whoever was the monarch before",
        )
        .interaction(&[DENETHOR, GARLAND])
        .seats(3)
        .hand(P0, &[KNIGHTS, GARLAND])
        .library(P2, &[Card::Island; 6])
        .actions(&[
            ME.casts(KNIGHTS),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, TurnStep::PrecombatMain),
            ME.activates(DENETHOR, 1),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(15),
            ME.casts(GARLAND),
            Resolve,
            ME.targets_player(Player(P2)),
            Resolve,
            Player(P2).designation(PlayerDesignation::Monarch, true),
            ME.answers(
                DecisionKind::TriggerOrder,
                Pick::Trigger {
                    card: KNIGHTS,
                    ability: 1,
                },
            ),
            // Garland's own trigger has no creature to target.
            stack(1),
            Resolve,
            Player(P2).life(18),
            THEM.life(15),
            ME.life(24),
        ]),
    ];
}
