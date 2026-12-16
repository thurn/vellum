// Generated from the card store by `just card header`: notes go below the end marker.
//! Oracle of Mul Daya {3}{G}
//! Creature — Elf Shaman, 2/2
//!
//! You may play an additional land on each of your turns.
//! Play with the top card of your library revealed.
//! You may play lands from the top of your library.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OracleOfMulDaya
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ORACLE: &str = Card::OracleOfMulDaya;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Play two lands from the top of the library, but not a nonland")
            .battlefield(P0, &[ORACLE])
            .library(P0, &[Card::Forest, Card::Plains, Prop::Vanilla])
            .actions(&[
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
                ME.library_top(&[Card::Plains, Prop::Vanilla]),
                ME.plays(Card::Plains),
                ME.controls(Card::Plains, 1),
                ME.library_top(&[Prop::Vanilla]),
            ]),
        Scenario::new("Lands from the top can only be played in a main phase with an empty stack")
            .battlefield(P0, &[ORACLE, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Prop::FlashCreature])
            .library(P0, &[Card::Forest, Card::Island])
            .actions(&[
                ME.casts(Prop::FlashCreature),
                ME.deciding(DecisionKind::Priority, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.library_top(&[Card::Forest, Card::Island]),
            ]),
        Scenario::new("Oracle allows only one additional land play, and only the first two")
            .battlefield(P0, &[ORACLE])
            .hand(P0, &[Card::Mountain])
            .library(P0, &[Card::Forest, Card::Plains, Card::Island])
            .actions(&[
                ME.plays(Card::Forest),
                ME.plays(Card::Plains),
                ME.controls(Card::Forest, 1),
                ME.controls(Card::Plains, 1),
                // No third land play: the Mountain in hand and the Island on top stay put.
                ME.deciding(DecisionKind::Attacker, 2),
            ]),
        Scenario::new("Oracle gives an opponent no additional land play")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[ORACLE])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P1, &[Card::Forest, Card::Plains])
            .actions(&[
                THEM.plays(Card::Forest),
                THEM.controls(Card::Forest, 1),
                THEM.deciding(DecisionKind::Attacker, 2),
            ]),
        Scenario::new("Oracle does not let an opponent play lands from their library")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[ORACLE])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P1, &[Card::Forest, Card::Plains])
            .actions(&[THEM.deciding(DecisionKind::Attacker, 2)]),
    ];
}
