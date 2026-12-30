// Generated from the card store by `just card header`: notes go below the end marker.
//! Oloro, Ageless Ascetic {3}{W}{U}{B}
//! Legendary Creature — Giant Soldier, 4/5
//!
//! At the beginning of your upkeep, you gain 2 life.
//! Whenever you gain life, you may pay {1}. If you do, draw a card and each opponent loses 1 life.
//! At the beginning of your upkeep, if Oloro is in the command zone, you gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OloroAgelessAscetic
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&gain_life(you(), 2)),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &sequence(&[draw(you(), 1), lose_life(each_opponent(), 1)]),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::IN_COMMAND_ZONE)
            .effect(&gain_life(you(), 2))
            .in_zones(ZoneSet::of(Zone::Command)),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop, Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OLORO: &str = Card::OloroAgelessAscetic;
    const PLAINS: &str = Card::Plains;
    const NECTAR: &str = Card::SacredNectar;

    /// A Commander game with Oloro in P0's command zone, before P0's second turn.
    const COMMANDED: Scenario = Scenario::new("commanded")
        .format(GameFormat::Commander)
        .at(2, P1, TurnStep::End)
        .command_zone(P0, &[OLORO])
        .command_zone(P1, &[Prop::Vanilla])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .life(P0, 40)
        .life(P1, 40);

    /// P0 controls Oloro and holds a sorcery that gains them 4 life, with {1} to spare for it.
    const fn gaining(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[NECTAR])
            .battlefield(P0, &[OLORO, PLAINS, PLAINS, PLAINS])
            .hand(P0, &[NECTAR])
            .library(P0, &[PLAINS; 4])
    }

    pub const SCENARIOS: &[Scenario] = &[
        COMMANDED
            .titled("Oloro's owner gains 2 life in their upkeep while Oloro is in the command zone")
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                stack(1),
                Resolve,
                // Oloro is not on the battlefield, so nothing sees the life gained.
                stack(0),
                ME.life(42),
                THEM.life(40),
                advance_to(4, TurnStep::PrecombatMain),
                ME.life(42),
            ]),
        COMMANDED
            .titled("an opponent's Oloro in the command zone gains them life in their upkeep")
            .command_zone(P0, &[Prop::Vanilla])
            .command_zone(P1, &[OLORO])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.life(40),
                THEM.life(40),
                advance_to(4, TurnStep::PrecombatMain),
                ME.life(40),
                THEM.life(42),
            ]),
        // Its command zone ability does nothing on the battlefield, and with no mana there is
        // nothing to pay for the life gained.
        Scenario::new("Oloro on the battlefield gains 2 life in the upkeep once")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[OLORO])
            .library(P0, &[PLAINS; 4])
            .library(P1, &[PLAINS; 4])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.life(22),
                THEM.life(20),
            ]),
        gaining("paying {1} for Oloro draws a card and makes the opponent lose 1 life").actions(&[
            ME.casts(NECTAR),
            Resolve,
            Resolve,
            ME.yes(),
            ME.life(24),
            ME.has_cards(Zone::Hand, 1),
            THEM.life(19),
        ]),
        gaining("a player may decline to pay for Oloro").actions(&[
            ME.casts(NECTAR),
            Resolve,
            Resolve,
            ME.no(),
            ME.life(24),
            ME.has_cards(Zone::Hand, 0),
            THEM.life(20),
        ]),
        gaining("each of two opponents loses 1 life to Oloro")
            .seats(3)
            .actions(&[
                ME.casts(NECTAR),
                Resolve,
                Resolve,
                ME.yes(),
                THEM.life(19),
                Player(P2).life(19),
            ]),
    ];
}
