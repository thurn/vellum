//! "Whenever you clash" ([`vellum_card::Act::Clashes`], [CR 701.30b]): "“Clash with an opponent”
//! means “Choose an opponent. You and that opponent each clash.”" Then what is said of that
//! opponent afterwards ([`vellum_card::Players::ClashOpponent`]), "any target that was dealt damage
//! this turn" ([`vellum_card::TargetSpec::any_target_dealt_damage`]), and an Aura that moves by an
//! ability it grants ([`vellum_card::Objects::Granter`]).
//!
//! [CR 701.30b]: https://yawgatog.com/resources/magic-rules/#R70130b

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const ECHOES: &str = names::SYLVAN_ECHOES;
const TRAP: &str = names::ENTANGLING_TRAP;
const REBELLION: &str = names::REBELLION_OF_THE_FLAMEKIN;
const GLANCE: &str = names::CAPTIVATING_GLANCE;
const LULLABY: &str = names::POLLEN_LULLABY;
const NEEDLE: &str = names::NEEDLE_DROP;
const BLIGHT: &str = names::NETTLEVINE_BLIGHT;
const AMBUSH: &str = names::GILT_LEAF_AMBUSH;
const BOLT: &str = names::LIGHTNING_BOLT;
const SPIDER: &str = names::GIANT_SPIDER;
const BEAR: &str = props::VANILLA.card;
/// A creature with defender, which never stops the game to ask whether it attacks.
const WALL: &str = names::WALL_OF_STONE;
const WURM: &str = names::CRAW_WURM;
const SHAMAN: &str = "Elemental Shaman Token";
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// A library whose top card beats a land in a clash.
const HIGH: &[&str] = &[BEAR, PLAINS, PLAINS, PLAINS];
/// A library whose top card has mana value 0.
const LOW: &[&str] = &[ISLAND, PLAINS, PLAINS, PLAINS];

/// Player 0 casts Gilt-Leaf Ambush, which clashes, with `card` out.
const fn clash(
    title: &'static str,
    permanents: &'static [&'static str],
    mine: &'static [&'static str],
    theirs: &'static [&'static str],
) -> Scenario {
    Scenario::new(title)
        .interaction(&[AMBUSH])
        .battlefield(P0, permanents)
        .hand(P0, &[AMBUSH])
        .library(P0, mine)
        .library(P1, theirs)
}

/// Player 1 casts Gilt-Leaf Ambush on their own turn and clashes with player 0.
const fn their_clash(
    title: &'static str,
    permanents: &'static [&'static str],
    mine: &'static [&'static str],
    theirs: &'static [&'static str],
) -> Scenario {
    Scenario::new(title)
        .interaction(&[AMBUSH])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, permanents)
        .battlefield(P1, &[FOREST, FOREST, FOREST, BEAR])
        .hand(P1, &[AMBUSH])
        .library(P0, mine)
        .library(P1, theirs)
}

/// "Whenever you clash and win".
const WINS: &[Scenario] = &[
    clash(
        "Sylvan Echoes draws after its controller wins a clash",
        &[ECHOES, FOREST, FOREST, FOREST],
        HIGH,
        LOW,
    )
    .actions(&[
        ME.casts(AMBUSH),
        Resolve,
        ME.yes(),
        THEM.yes(),
        stack(1),
        Resolve,
        ME.yes(),
        ME.has(Zone::Hand, BEAR, 1),
    ]),
    clash(
        "Sylvan Echoes does nothing after a lost clash",
        &[ECHOES, FOREST, FOREST, FOREST],
        LOW,
        HIGH,
    )
    .actions(&[
        ME.casts(AMBUSH),
        Resolve,
        ME.yes(),
        THEM.yes(),
        // The question whether to draw would stop the game on the way.
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.has(Zone::Hand, ISLAND, 0),
    ]),
    clash(
        "Sylvan Echoes does nothing after a tied clash",
        &[ECHOES, FOREST, FOREST, FOREST],
        LOW,
        LOW,
    )
    .actions(&[
        ME.casts(AMBUSH),
        Resolve,
        ME.yes(),
        THEM.yes(),
        // The question whether to draw would stop the game on the way.
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.has(Zone::Hand, ISLAND, 0),
    ]),
    // "If you win a clash initiated by a spell or ability an opponent controls, the ability will
    // still trigger."
    their_clash(
        "Sylvan Echoes draws after winning a clash that an opponent started",
        &[ECHOES],
        HIGH,
        LOW,
    )
    .actions(&[
        THEM.casts(AMBUSH),
        Resolve,
        THEM.yes(),
        ME.yes(),
        stack(1),
        Resolve,
        ME.yes(),
        ME.has(Zone::Hand, BEAR, 1),
    ]),
];

/// "Whenever you clash ... If you won", after an instruction of its own.
const CLASHES: &[Scenario] = &[
    clash(
        "Entangling Trap keeps the creature tapped after a won clash",
        &[TRAP, FOREST, FOREST, FOREST],
        HIGH,
        LOW,
    )
    .battlefield(P1, &[BEAR])
    .actions(&[
        ME.casts(AMBUSH),
        Resolve,
        ME.yes(),
        THEM.yes(),
        stack(1),
        Resolve,
        THEM.tapped(BEAR, 1),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.tapped(BEAR, 1),
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(4, TurnStep::PrecombatMain),
        THEM.tapped(BEAR, 0),
    ]),
    clash(
        "Entangling Trap only taps the creature after a lost clash",
        &[TRAP, FOREST, FOREST, FOREST],
        LOW,
        HIGH,
    )
    .battlefield(P1, &[BEAR])
    .actions(&[
        ME.casts(AMBUSH),
        Resolve,
        ME.yes(),
        THEM.yes(),
        stack(1),
        Resolve,
        THEM.tapped(BEAR, 1),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.tapped(BEAR, 0),
    ]),
    clash(
        "Entangling Trap only taps the creature after a tied clash",
        &[TRAP, FOREST, FOREST, FOREST],
        LOW,
        LOW,
    )
    .battlefield(P1, &[BEAR])
    .actions(&[
        ME.casts(AMBUSH),
        Resolve,
        ME.yes(),
        THEM.yes(),
        Resolve,
        THEM.tapped(BEAR, 1),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.tapped(BEAR, 0),
    ]),
];

/// The same, of a clash that an opponent started: "Likewise, you can still win the clash even if
/// you weren't the player to initiate it."
const CLASHED_WITH: &[Scenario] = &[
    // The two Elves that Gilt-Leaf Ambush made are targets too.
    their_clash(
        "Entangling Trap triggers on a clash that an opponent started and lost",
        &[TRAP],
        HIGH,
        LOW,
    )
    .actions(&[
        THEM.casts(AMBUSH),
        Resolve,
        THEM.yes(),
        ME.yes(),
        ME.targets(BEAR),
        Resolve,
        THEM.tapped(BEAR, 1),
        advance_to(4, TurnStep::PrecombatMain),
        THEM.tapped(BEAR, 1),
    ]),
];

/// The token's haste, of a condition two instructions after the trigger.
const TOKENS: &[Scenario] = &[
    clash(
        "Rebellion of the Flamekin's token has haste after a won clash",
        &[REBELLION, FOREST, FOREST, FOREST, FOREST],
        HIGH,
        LOW,
    )
    .actions(&[
        ME.casts(AMBUSH),
        Resolve,
        ME.yes(),
        THEM.yes(),
        Resolve,
        ME.yes(),
        ME.token_pt(SHAMAN, 3, 1),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(SHAMAN),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(17),
    ]),
    clash(
        "Rebellion of the Flamekin's token has no haste after a lost clash",
        &[REBELLION, FOREST, FOREST, FOREST, FOREST],
        LOW,
        HIGH,
    )
    .actions(&[
        ME.casts(AMBUSH),
        Resolve,
        ME.yes(),
        THEM.yes(),
        Resolve,
        ME.yes(),
        ME.token_pt(SHAMAN, 3, 1),
        // A creature that could attack would stop the game on the way.
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(20),
    ]),
];

/// "Those creatures" after a clash are the tokens made before it.
const THOSE: &[Scenario] =
    &[
        Scenario::new("Gilt-Leaf Ambush's Elves have deathtouch after a won clash")
            .interaction(&[WURM])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .hand(P0, &[AMBUSH])
            .library(P0, HIGH)
            .battlefield(P1, &[WURM])
            .library(P1, LOW)
            .actions(&[
                ME.casts(AMBUSH),
                Resolve,
                THEM.yes(),
                ME.yes(),
                THEM.attacks_with(WURM),
                ME.chooses(DecisionKind::Blocker, "Elf Warrior Token"),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, WURM, 1),
            ]),
    ];

/// "Otherwise, that player gains control of enchanted creature."
const GIVEN: &[Scenario] = &[
    Scenario::new("Captivating Glance takes the creature after a won clash")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[GLANCE])
        .battlefield(P1, &[BEAR])
        .library(P0, HIGH)
        .library(P1, LOW)
        .actions(&[
            ME.casts(GLANCE),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            THEM.yes(),
            ME.controls(BEAR, 1),
            ME.controls(GLANCE, 1),
        ]),
    Scenario::new("Captivating Glance gives the creature away after a tied clash")
        .interaction(&[WALL])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, WALL])
        .hand(P0, &[GLANCE])
        .library(P0, LOW)
        .library(P1, LOW)
        .actions(&[
            ME.casts(GLANCE),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            THEM.yes(),
            THEM.controls(WALL, 1),
            ME.controls(GLANCE, 1),
        ]),
    POD.titled("Captivating Glance gives the creature to the opponent it clashed with")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[GLANCE])
        .battlefield(P1, &[BEAR])
        .library(P0, LOW)
        .library(P1, LOW)
        .library(P2, HIGH)
        .actions(&[
            Player(P0).casts(GLANCE),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            Player(P0).chooses_player(Player(P2)),
            Player(P0).yes(),
            Player(P2).yes(),
            Player(P1).controls(BEAR, 0),
            Player(P2).controls(BEAR, 1),
        ]),
];

/// "Creatures that player controls don't untap during the player's next untap step."
const KEPT_TAPPED: &[Scenario] = &[
    Scenario::new("Pollen Lullaby keeps no creature tapped after a lost clash")
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[LULLABY])
        .permanents(P1, &[Permanent::new(BEAR).tapped()])
        .library(P0, LOW)
        .library(P1, HIGH)
        .actions(&[
            ME.casts(LULLABY),
            Resolve,
            ME.yes(),
            THEM.yes(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.tapped(BEAR, 0),
        ]),
    POD.titled("Pollen Lullaby keeps tapped the creatures of the opponent it clashed with")
        .interaction(&[ADELINE, URZA, REKI, WALL])
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[LULLABY])
        .permanents(P1, &[Permanent::new(WALL).tapped()])
        .permanents(
            P2,
            &[
                Permanent::new(WALL).tapped(),
                Permanent::new(FOREST).tapped(),
            ],
        )
        .library(P0, HIGH)
        .library(P1, LOW)
        .library(P2, LOW)
        .actions(&[
            Player(P0).casts(LULLABY),
            Resolve,
            Player(P0).chooses_player(Player(P2)),
            Player(P0).yes(),
            Player(P2).yes(),
            advance_to(2, TurnStep::PrecombatMain),
            Player(P1).tapped(WALL, 0),
            advance_to(3, TurnStep::PrecombatMain),
            Player(P2).tapped(WALL, 1),
            Player(P2).tapped(FOREST, 0),
        ]),
];

/// Whether player 0 can cast Needle Drop.
const fn castable(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card: NEEDLE,
        available,
    })
}

/// "Any target that was dealt damage this turn".
const DAMAGED: &[Scenario] = &[
    // Player 1's undamaged creature and player 0 are no targets, so player 1 is the only one.
    Scenario::new("Needle Drop finds only the player that was dealt damage")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[NEEDLE, BOLT])
        .library(P0, &[PLAINS, ISLAND])
        .battlefield(P1, &[BEAR])
        .actions(&[
            castable(false),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            castable(true),
            ME.casts(NEEDLE),
            Resolve,
            THEM.life(16),
            THEM.controls(BEAR, 1),
            ME.has(Zone::Hand, PLAINS, 1),
        ]),
    Scenario::new("Needle Drop finds only the creature that was dealt damage")
        .interaction(&[BOLT, SPIDER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[NEEDLE, BOLT])
        .library(P0, &[PLAINS, ISLAND])
        .battlefield(P1, &[BEAR, SPIDER])
        .actions(&[
            castable(false),
            ME.casts(BOLT),
            ME.targets(SPIDER),
            Resolve,
            THEM.controls(SPIDER, 1),
            ME.casts(NEEDLE),
            Resolve,
            THEM.controls(SPIDER, 0),
            THEM.controls(BEAR, 1),
            THEM.life(20),
            ME.has(Zone::Hand, PLAINS, 1),
        ]),
    Scenario::new("Needle Drop finds no player dealt damage on an earlier turn")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[NEEDLE, BOLT])
        .library(P0, &[PLAINS, ISLAND])
        .library(P1, &[PLAINS, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            castable(true),
            advance_to(3, TurnStep::PrecombatMain),
            castable(false),
        ]),
];

/// Player 0 enchants player 1's creature with Nettlevine Blight.
const fn blighted(title: &'static str) -> Scenario {
    Scenario::new(title)
        .battlefield(P0, &[SWAMP; 6])
        .hand(P0, &[BLIGHT])
        .library(P0, &[PLAINS, PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
}

/// "Sacrifice this permanent and attach Nettlevine Blight to a creature or land you control."
const MOVED: &[Scenario] = &[
    blighted("Nettlevine Blight moves from permanent to permanent of the same player")
        .interaction(&[WALL])
        .battlefield(P1, &[WALL, FOREST, MOUNTAIN])
        .actions(&[
            ME.casts(BLIGHT),
            ME.targets(WALL),
            Resolve,
            // The end step of player 0's own turn is nothing to the creature's controller.
            advance_to(2, TurnStep::End),
            THEM.controls(WALL, 1),
            stack(1),
            Resolve,
            THEM.picks(FOREST),
            THEM.has(Zone::Graveyard, WALL, 1),
            ME.controls(BLIGHT, 1),
            advance_to(4, TurnStep::End),
            Resolve,
            THEM.has(Zone::Graveyard, FOREST, 1),
            THEM.controls(MOUNTAIN, 1),
            ME.controls(BLIGHT, 1),
        ]),
    // The Aura targets nothing as it moves.
    blighted("Nettlevine Blight moves onto a creature with shroud")
        .interaction(&[WALL, names::ELVISH_LOOKOUT])
        .battlefield(P1, &[WALL, names::ELVISH_LOOKOUT])
        .actions(&[
            ME.casts(BLIGHT),
            ME.targets(WALL),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(2, TurnStep::End),
            Resolve,
            THEM.has(Zone::Graveyard, WALL, 1),
            THEM.controls(names::ELVISH_LOOKOUT, 1),
            ME.controls(BLIGHT, 1),
        ]),
    // White Knight can't be enchanted by a black Aura, so there is no question.
    blighted("Nettlevine Blight can't be put on a creature with protection from black")
        .interaction(&[WALL, names::WHITE_KNIGHT])
        .battlefield(P1, &[WALL, names::WHITE_KNIGHT, FOREST])
        .actions(&[
            ME.casts(BLIGHT),
            ME.targets(WALL),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(2, TurnStep::End),
            Resolve,
            THEM.has(Zone::Graveyard, WALL, 1),
            ME.controls(BLIGHT, 1),
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(4, TurnStep::End),
            Resolve,
            THEM.has(Zone::Graveyard, FOREST, 1),
            ME.has(Zone::Graveyard, BLIGHT, 1),
        ]),
    blighted("Nettlevine Blight goes to the graveyard with nothing left to enchant")
        .interaction(&[WALL])
        .battlefield(P1, &[WALL])
        .actions(&[
            ME.casts(BLIGHT),
            ME.targets(WALL),
            Resolve,
            advance_to(2, TurnStep::End),
            Resolve,
            THEM.has(Zone::Graveyard, WALL, 1),
            ME.has(Zone::Graveyard, BLIGHT, 1),
        ]),
    // The first ability moves its own Aura. The other Aura is attached to nothing by then, so it
    // goes to the graveyard, and its ability does nothing.
    blighted("Of two Nettlevine Blights on one creature, one moves")
        .interaction(&[WALL])
        .battlefield(P0, &[SWAMP; 12])
        .hand(P0, &[BLIGHT, BLIGHT])
        .battlefield(P1, &[WALL, FOREST])
        .actions(&[
            ME.casts(BLIGHT),
            ME.targets(WALL),
            Resolve,
            ME.casts(BLIGHT),
            ME.targets(WALL),
            Resolve,
            advance_to(2, TurnStep::End),
            Resolve,
            THEM.has(Zone::Graveyard, WALL, 1),
            ME.controls(BLIGHT, 1),
            ME.has(Zone::Graveyard, BLIGHT, 1),
            Resolve,
            THEM.controls(FOREST, 1),
            ME.controls(BLIGHT, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ECHOES, WINS),
    (TRAP, CLASHES),
    (TRAP, CLASHED_WITH),
    (REBELLION, TOKENS),
    (AMBUSH, THOSE),
    (GLANCE, GIVEN),
    (LULLABY, KEPT_TAPPED),
    (NEEDLE, DAMAGED),
    (BLIGHT, MOVED),
];
