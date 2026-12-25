//! Triggers on what a whole combat or a whole zone change does: cards put into exile together,
//! creatures attacking one player, each combat of a turn, and who attacked in this one. With
//! them, a modal trigger that forgets its modes with the turn and a spell cast by a player who
//! does not own it.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const KETRAMOSE: &str = names::KETRAMOSE_THE_NEW_DAWN;
const GONTI: &str = names::GONTI_NIGHT_MINISTER;
const STRATEGIST: &str = names::SABOTAGE_STRATEGIST;
const THROTTLE: &str = names::FULL_THROTTLE;
const MONUMENT: &str = names::MONUMENT_TO_ENDURANCE;
const SWASHBUCKLER: &str = names::FEARLESS_SWASHBUCKLER;

const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const SUMMONING: &str = names::INKLING_SUMMONING;
const JUDGMENT: &str = names::FINAL_JUDGMENT;
const BOG: &str = names::BOJUKA_BOG;
const BOLT: &str = names::LIGHTNING_BOLT;
const GNOMES: &str = names::PATCHWORK_GNOMES;
const SKIFF: &str = names::SKY_SKIFF;
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const WALKER: &str = props::PLANESWALKER.card;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const TREASURE: &str = "Treasure Token";
const GENKU: &str = names::GENKU_FUTURE_SHAPER;
const CRYPT: &str = names::TORMODS_CRYPT;
const CLEANSING: &str = names::PLANAR_CLEANSING;
const FOX: &str = "Fox Token";
const MOONFOLK: &str = "Moonfolk Token";
const RAT: &str = "Rat Token";

/// "Whenever one or more cards are put into exile from graveyards and/or the battlefield during
/// your turn", and "unless there are seven or more cards in exile".
const EXILED: &[Scenario] = &[
    Scenario::new("The seventh exiled card draws a card and lets Ketramose attack")
        .interaction(&[SWORDS])
        .battlefield(P0, &[KETRAMOSE, BEARS, SAMBAR, PLAINS])
        .hand(P0, &[SWORDS])
        .library(P0, &[ISLAND, ISLAND])
        .exile(P0, &[ISLAND, ISLAND, ISLAND])
        .exile(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SWORDS),
            ME.targets(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.life(21),
            ME.has_cards(Zone::Hand, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KETRAMOSE),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.life(25),
        ]),
    Scenario::new("With six cards in exile only the other creature may attack")
        .battlefield(P0, &[KETRAMOSE, SAMBAR])
        .exile(P0, &[ISLAND, ISLAND, ISLAND])
        .exile(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 2),
            ME.attacks_with(SAMBAR),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("Ketramose exiled among other creatures sees them all go and triggers once")
        .interaction(&[JUDGMENT])
        .battlefield(
            P0,
            &[
                KETRAMOSE, BEARS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .battlefield(P1, &[SAMBAR])
        .hand(P0, &[JUDGMENT])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(JUDGMENT),
            Resolve,
            ME.has(Zone::Exile, KETRAMOSE, 1),
            stack(1),
            Resolve,
            ME.life(19),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("An opponent's whole graveyard put into exile triggers Ketramose once")
        .interaction(&[BOG])
        .battlefield(P0, &[KETRAMOSE])
        .hand(P0, &[BOG])
        .graveyard(P1, &[ISLAND, PLAINS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.plays(BOG),
            ME.targets_player(THEM),
            Resolve,
            THEM.has_cards(Zone::Exile, 2),
            stack(1),
            Resolve,
            ME.life(19),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("A creature exiled on an opponent's turn draws nothing")
        .interaction(&[SWORDS])
        .battlefield(P0, &[KETRAMOSE, BEARS])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[SWORDS])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(SWORDS),
            THEM.targets(BEARS),
            Resolve,
            stack(0),
            ME.life(22),
        ]),
    Scenario::new("A token put into exile is no card and draws nothing")
        .interaction(&[SWORDS, SUMMONING])
        .battlefield(P0, &[KETRAMOSE, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[SUMMONING, SWORDS])
        .actions(&[
            ME.casts(SUMMONING),
            Resolve,
            ME.casts(SWORDS),
            ME.targets("Inkling Token"),
            Resolve,
            stack(0),
            ME.controls("Inkling Token", 0),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// A three-seat Commander game, as the library's multiplayer scenarios play it.
const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
    .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
    .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA]);

/// The commanders of [`POD`].
const COMMANDERS: &[&str] = &[
    names::ADELINE_RESPLENDENT_CATHAR,
    names::URZA_LORD_HIGH_ARTIFICER,
    names::REKI_THE_HISTORY_OF_KAMIGAWA,
];

/// [`COMMANDERS`] and the spell cast from exile.
const COMMANDERS_AND_BOLT: &[&str] = &[COMMANDERS[0], COMMANDERS[1], COMMANDERS[2], BOLT];

const THIRD: Player = Player(P2);

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// "A spell they don't own" and "deals combat damage to one of your opponents, its controller
/// looks at the top card of that opponent's library".
const NOT_OWNED: &[Scenario] = &[
    Scenario::new("Gonti exiles an opponent's card, whose cast with any mana makes a Treasure")
        .interaction(&[BOLT])
        .battlefield(P0, &[GONTI, ISLAND])
        .library(P1, &[BOLT, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GONTI),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.has_cards(Zone::Exile, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.controls(TREASURE, 1),
            Resolve,
            THEM.life(14),
        ]),
    POD.titled(
        "One opponent's creature damages another, and its controller gets card and Treasure",
    )
    .interaction(COMMANDERS_AND_BOLT)
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[GONTI])
    .battlefield(P1, &[BEARS, ISLAND])
    .library(P2, &[BOLT, ISLAND])
    .actions(&[
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.attacks_with(BEARS),
        attacks(THEM, THIRD),
        advance_to(2, TurnStep::CombatDamage),
        stack(1),
        Resolve,
        THIRD.has_cards(Zone::Exile, 1),
        advance_to(2, TurnStep::PostcombatMain),
        THEM.casts(BOLT),
        THEM.targets_player(THIRD),
        stack(2),
        Resolve,
        THEM.controls(TREASURE, 1),
        ME.controls(TREASURE, 0),
        Resolve,
        THIRD.life(35),
    ]),
    Scenario::new("A player who casts a spell they own makes no Treasure")
        .interaction(&[BOLT])
        .battlefield(P0, &[GONTI, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            ME.controls(TREASURE, 0),
        ]),
];

/// "Whenever one or more creatures attack you, those creatures get -1/-0 until end of turn."
const ATTACK_YOU: &[Scenario] = &[
    Scenario::new("Both creatures attacking Sabotage Strategist's controller get -1/-0")
        .battlefield(P0, &[STRATEGIST])
        .battlefield(P1, &[BEARS, SAMBAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(SAMBAR),
            advance_to(2, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            THEM.pt(BEARS, 1, 2),
            THEM.pt(SAMBAR, 1, 1),
        ]),
    Scenario::new("Only the creature attacking the player gets -1/-0, not one attacking Jace")
        .battlefield(P0, &[STRATEGIST, WALKER])
        .battlefield(P1, &[BEARS, SAMBAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            THEM.attacks_with(SAMBAR),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(2, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            THEM.pt(BEARS, 1, 2),
            THEM.pt(SAMBAR, 2, 1),
        ]),
    POD.titled("The creature that attacks another player keeps its power")
        .interaction(COMMANDERS)
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(STRATEGIST).tapped()])
        .battlefield(P1, &[BEARS, SAMBAR])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            attacks(THEM, ME),
            THEM.attacks_with(SAMBAR),
            attacks(THEM, THIRD),
            stack(1),
            Resolve,
            THEM.pt(BEARS, 1, 2),
            THEM.pt(SAMBAR, 2, 1),
            advance_to(3, TurnStep::Upkeep),
            THEM.pt(BEARS, 2, 2),
        ]),
    Scenario::new("Creatures that attack an opponent keep their power")
        .battlefield(P0, &[STRATEGIST, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
];

/// "At the beginning of each combat this turn, untap all creatures that attacked this turn."
const EACH_COMBAT: &[Scenario] =
    &[
        Scenario::new("Full Throttle untaps the attackers at each of the turn's three combats")
            .permanents(
                P0,
                &[
                    Permanent::new(BEARS),
                    Permanent::new(SAMBAR).tapped(),
                    Permanent::new(MOUNTAIN),
                    Permanent::new(MOUNTAIN),
                    Permanent::new(MOUNTAIN),
                    Permanent::new(MOUNTAIN),
                    Permanent::new(MOUNTAIN),
                    Permanent::new(MOUNTAIN),
                ],
            )
            .hand(P0, &[THROTTLE])
            .actions(&[
                ME.casts(THROTTLE),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                stack(1),
                Resolve,
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
                ME.tapped(BEARS, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                stack(1),
                Resolve,
                ME.tapped(BEARS, 0),
                ME.tapped(SAMBAR, 1),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                advance_to(1, TurnStep::BeginningOfCombat),
                stack(1),
                Resolve,
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
            ]),
    ];

/// `who` chooses the mode printed at `index`, counted from 0.
const fn mode(who: Player, index: u8) -> Action {
    who.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

/// "Choose one that hasn't been chosen this turn —".
const UNCHOSEN: &[Scenario] =
    &[
        Scenario::new("Each mode of Monument to Endurance is chosen once a turn")
            .interaction(&[GNOMES])
            .battlefield(P0, &[MONUMENT, GNOMES])
            .hand(P0, &[ISLAND; 5])
            .library(P0, &[ISLAND; 4])
            .library(P1, &[ISLAND; 4])
            .actions(&[
                ME.activates(GNOMES, 0),
                ME.deciding(DecisionKind::Mode, 3),
                mode(ME, 2),
                Resolve,
                THEM.life(17),
                Resolve,
                ME.activates(GNOMES, 0),
                ME.deciding(DecisionKind::Mode, 2),
                mode(ME, 1),
                Resolve,
                ME.controls(TREASURE, 1),
                Resolve,
                ME.activates(GNOMES, 0),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
                Resolve,
                // Every mode has been chosen this turn, so only the Gnomes' ability is left.
                ME.activates(GNOMES, 0),
                stack(1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                THEM.passes(),
                ME.activates(GNOMES, 0),
                ME.deciding(DecisionKind::Mode, 3),
                mode(ME, 2),
                Resolve,
                THEM.life(14),
            ]),
    ];

/// "Whenever another nontoken permanent you control leaves the battlefield, choose one that hasn't
/// been chosen this turn": once for each, and different modes while its source is there or not.
const CHARACTERISTICS: &[Scenario] = &[
    Scenario::new("Each permanent that leaves gives another token until all three are made")
        .interaction(&[CRYPT, SWORDS])
        .battlefield(P0, &[GENKU, CRYPT, CRYPT, CRYPT, CRYPT, PLAINS])
        .hand(P0, &[SWORDS])
        .actions(&[
            ME.activates(CRYPT, 0),
            ME.targets_player(THEM),
            ME.deciding(DecisionKind::Mode, 3),
            mode(ME, 2),
            Resolve,
            ME.token_pt(RAT, 1, 1),
            Resolve,
            // A token that leaves makes none.
            ME.casts(SWORDS),
            ME.targets(RAT),
            Resolve,
            stack(0),
            ME.activates(CRYPT, 0),
            ME.targets_player(THEM),
            ME.deciding(DecisionKind::Mode, 2),
            mode(ME, 1),
            Resolve,
            ME.token_pt(MOONFOLK, 1, 2),
            Resolve,
            ME.activates(CRYPT, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.token_pt(FOX, 2, 2),
            Resolve,
            // Every mode has been chosen this turn, so only the Crypt's ability is left.
            ME.activates(CRYPT, 0),
            ME.targets_player(THEM),
            ME.has(Zone::Graveyard, CRYPT, 4),
            ME.controls(FOX, 1),
            ME.controls(MOONFOLK, 1),
            ME.controls(RAT, 0),
        ]),
    Scenario::new("Genku destroyed with other permanents chooses another mode for each")
        .interaction(&[CLEANSING])
        .battlefield(
            P0,
            &[
                GENKU, BEARS, SAMBAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[CLEANSING])
        .actions(&[
            ME.casts(CLEANSING),
            Resolve,
            ME.has(Zone::Graveyard, GENKU, 1),
            ME.chooses(DecisionKind::TriggerOrder, GENKU),
            ME.deciding(DecisionKind::Mode, 3),
            mode(ME, 0),
            ME.deciding(DecisionKind::Mode, 2),
            mode(ME, 2),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(FOX, 1),
            ME.controls(RAT, 1),
        ]),
    Scenario::new("Genku destroyed with others remembers a mode chosen earlier in the turn")
        .interaction(&[CLEANSING, CRYPT])
        .battlefield(
            P0,
            &[
                GENKU, BEARS, SAMBAR, CRYPT, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .battlefield(P1, &[GENKU])
        .hand(P0, &[CLEANSING])
        .actions(&[
            ME.activates(CRYPT, 0),
            ME.targets_player(THEM),
            mode(ME, 1),
            Resolve,
            Resolve,
            ME.controls(MOONFOLK, 1),
            ME.casts(CLEANSING),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, GENKU),
            ME.deciding(DecisionKind::Mode, 2),
            mode(ME, 0),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(FOX, 1),
            ME.controls(RAT, 1),
            ME.controls(MOONFOLK, 0),
            THEM.controls(FOX, 0),
        ]),
];

/// "If a Pirate and a Vehicle attacked this combat".
const THIS_COMBAT: &[Scenario] = &[
    Scenario::new("Fearless Swashbuckler attacks with a Vehicle, draws three and discards two")
        .interaction(&[SKIFF])
        .battlefield(P0, &[SWASHBUCKLER, SKIFF, BEARS])
        .hand(P1, &[ISLAND])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.activates(SKIFF, 0),
            ME.picks(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SWASHBUCKLER),
            ME.attacks_with(SKIFF),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.has_cards(Zone::Graveyard, 2),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("A Vehicle that attacked in an earlier combat does not count in this one")
        .interaction(&[SKIFF, ASSAULT])
        .battlefield(
            P0,
            &[
                SWASHBUCKLER,
                SKIFF,
                BEARS,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[ASSAULT])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.activates(SKIFF, 0),
            ME.picks(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SKIFF),
            ME.done_attacking(),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SWASHBUCKLER),
            ME.done_attacking(),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KETRAMOSE, EXILED),
    (GONTI, NOT_OWNED),
    (STRATEGIST, ATTACK_YOU),
    (THROTTLE, EACH_COMBAT),
    (MONUMENT, UNCHOSEN),
    (GENKU, CHARACTERISTICS),
    (SWASHBUCKLER, THIS_COMBAT),
];
