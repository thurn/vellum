// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon of Coronation {4}{W}{W}
//! Creature — Archon, 5/5
//!
//! Flying
//! When this creature enters, you become the monarch.
//! As long as you're the monarch, damage doesn't cause you to lose life. (When a creature deals
//! combat damage to you, its controller still becomes the monarch.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CROWNED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::NO_LIFE_LOSS_FROM_DAMAGE),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::ArchonOfCoronation
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::rule_change(&CROWNED)
            .only_if(&Condition::Holds(Players::You, PlayerDesignation::Monarch)),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARCHON: &str = Card::ArchonOfCoronation;
    const ISAMARU: &str = Card::IsamaruHoundOfKonda;
    const BEARS: &str = Card::GrizzlyBears;
    const HAWK: &str = Card::HealersHawk;
    const ELF: &str = Card::GlistenerElf;
    const GREED: &str = Card::Greed;
    const BLOOD: &str = Card::SignInBlood;
    const BOLT: &str = Card::LightningBolt;

    /// P0 casts the Archon and becomes the monarch.
    const CROWNED: Scenario = Scenario::new("the Archon's controller is the monarch")
        .hand(P0, &[ARCHON])
        .library(P0, &[Card::Plains; 8])
        .library(P1, &[Card::Island; 8]);

    const CROWN: [Action; 3] = [ME.casts(ARCHON), Resolve, Resolve];

    const fn attacks(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player { player: defender.0 },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Combat damage from a commander takes no life, still counts, and still passes the crown.
        // The next hit, from the other opponent, takes life.
        CROWNED
            .titled("the monarch loses life to damage again once another player takes the crown")
            .interaction(&[
                Card::AdelineResplendentCathar,
                Card::RekiTheHistoryOfKamigawa,
            ])
            .seats(3)
            .format(GameFormat::Commander)
            .command_zone(P0, &[Card::AdelineResplendentCathar])
            .command_zone(P2, &[Card::RekiTheHistoryOfKamigawa])
            .battlefield(P0, &[Card::Plains; 6])
            .commander(P1, ISAMARU)
            .battlefield(P1, &[ISAMARU])
            .battlefield(P2, &[BEARS])
            .library(P2, &[Card::Forest; 8])
            .actions(&[
                CROWN[0],
                CROWN[1],
                CROWN[2],
                ME.designation(PlayerDesignation::Monarch, true),
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P1).passes(),
                Player(P1).attacks_with(ISAMARU),
                attacks(Player(P1), ME),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(40),
                Player(P1).commander_damage_to(P0, 2),
                Player(P1).designation(PlayerDesignation::Monarch, true),
                advance_to(3, TurnStep::BeginningOfCombat),
                Player(P2).passes(),
                Player(P2).attacks_with(BEARS),
                attacks(Player(P2), ME),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(3, TurnStep::PostcombatMain),
                ME.life(38),
            ]),
        CROWNED
            .titled("a commander's 21st combat damage still loses the monarch the game")
            .interaction(&[Card::AdelineResplendentCathar])
            .format(GameFormat::Commander)
            .command_zone(P0, &[Card::AdelineResplendentCathar])
            .battlefield(P0, &[Card::Plains; 6])
            .commander(P1, ISAMARU)
            .battlefield(P1, &[ISAMARU])
            .commander_damage(P0, P1, 19)
            .actions(&[
                CROWN[0],
                CROWN[1],
                CROWN[2],
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(ISAMARU),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                wins(THEM),
            ]),
        CROWNED
            .titled("lifelink damage to the monarch still gains its controller life")
            .battlefield(P0, &[Card::Plains; 6])
            .battlefield(P1, &[HAWK])
            .actions(&[
                CROWN[0],
                CROWN[1],
                CROWN[2],
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(HAWK),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.life(21),
            ]),
        CROWNED
            .titled("infect damage to the monarch still gives poison counters")
            .battlefield(P0, &[Card::Plains; 6])
            .battlefield(P1, &[ELF])
            .actions(&[
                CROWN[0],
                CROWN[1],
                CROWN[2],
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(ELF),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                ME.player_counters(CounterKind::Poison, 1),
                THEM.designation(PlayerDesignation::Monarch, true),
            ]),
        CROWNED
            .titled("the monarch still pays life and loses it to effects but not to a Bolt")
            .interaction(&[GREED, BLOOD, BOLT])
            .battlefield(
                P0,
                &[
                    GREED,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[ARCHON, BLOOD, BOLT])
            .actions(&[
                CROWN[0],
                CROWN[1],
                CROWN[2],
                ME.casts(BOLT),
                ME.targets_player(ME),
                Resolve,
                ME.life(20),
                ME.activates(GREED, 0),
                Resolve,
                ME.life(18),
                ME.casts(BLOOD),
                ME.targets_player(ME),
                Resolve,
                ME.life(16),
            ]),
    ];
}
