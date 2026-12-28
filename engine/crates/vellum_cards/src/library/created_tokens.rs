//! What happened earlier in the turn: the tokens a player created
//! ([`vellum_card::Tally::TokensCreated`]), the cards put into a graveyard from a hand or a library,
//! and combat damage dealt by a creature of a type
//! ([`vellum_card::Condition::DealtCombatDamageBy`]). And abilities activated in a graveyard
//! ([`vellum_card::Trigger::activates_ability_of_a_graveyard_card`]), or of any permanent.

use vellum_card::{Castings, CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const IDOL: &str = names::IDOL_OF_OBLIVION;
const THALISSE: &str = names::THALISSE_REVERENT_MEDIUM;
const WELCOME: &str = names::WELCOME_THE_DEAD;
const MONARCH: &str = names::LOST_MONARCH_OF_IFNIR;
const MENTOR: &str = names::WIZENED_MENTOR;
const NEERDIV: &str = names::NEERDIV_DEVIOUS_DIVER;
const TAEKO: &str = names::TAEKO_THE_PATIENT_AVALANCHE;

/// "Create two 1/1 red Goblin creature tokens." {1}{R}.
const FODDER: &str = names::DRAGON_FODDER;
/// "Create two 1/1 white Soldier creature tokens." {1}{W}, an instant.
const ALARM: &str = names::RAISE_THE_ALARM;
const BOLT: &str = names::LIGHTNING_BOLT;
/// "Return target creature to its owner's hand." {U}.
const BOUNCE: &str = names::UNSUMMON;
/// "Mill two cards. Draw a card." {U}.
const MILL: &str = names::MENTAL_NOTE;
/// "Draw a card. Flashback {2}{U}."
const TWICE: &str = names::THINK_TWICE;
/// "{1}{B}: Return this card from your graveyard to the battlefield tapped."
const SKELETON: &str = names::REASSEMBLING_SKELETON;
/// "{1}, Exile this card from your graveyard: Add one mana of any color."
const LANTERN: &str = names::JACK_O_LANTERN;
/// "{1}, {T}, Sacrifice this artifact: Draw a card."
const STONE: &str = names::MIND_STONE;
/// "Cycling {2}."
const DISCIPLE: &str = names::DISCIPLE_OF_GRACE;
/// "You may cast target instant or sorcery card from an opponent's graveyard without paying its
/// mana cost."
const PLUNDER: &str = names::MEMORY_PLUNDER;
/// "After this main phase, there is an additional combat phase followed by an additional main
/// phase."
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
/// A 2/2 Zombie with no abilities.
const CORPSE: &str = names::WALKING_CORPSE;
const BEARS: &str = props::GREEN_CREATURE.card;

const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const GOBLIN: &str = "Goblin Token";
const SPIRIT: &str = "Spirit Token";
const ZOMBIE: &str = "Zombie Token";
const DRUID: &str = "Zombie Druid Token";

/// "Activate only if you created a token this turn."
const ASKED: &[Scenario] = &[
    Scenario::new("Idol of Oblivion draws only once its controller has created a token")
        .interaction(&[FODDER])
        .battlefield(P0, &[IDOL, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FODDER])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.can_activate(IDOL, false),
            ME.casts(FODDER),
            Resolve,
            ME.activates(IDOL, 0),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Idol of Oblivion doesn't count the tokens an opponent created")
        .interaction(&[ALARM, FODDER])
        .battlefield(P0, &[IDOL, MOUNTAIN, MOUNTAIN])
        // A spell that player 0 could cast, so that they have priority again afterwards.
        .hand(P0, &[FODDER])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[ALARM])
        .actions(&[
            ME.passes(),
            THEM.casts(ALARM),
            THEM.controls("Soldier Token", 2),
            ME.can_activate(IDOL, false),
        ]),
    Scenario::new("Idol of Oblivion forgets the tokens of the turn before")
        .interaction(&[FODDER])
        .battlefield(P0, &[IDOL, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        // The second spell gives player 0 something to do in the later turn.
        .hand(P0, &[FODDER, FODDER])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(FODDER),
            Resolve,
            ME.can_activate(IDOL, true),
            advance_to(3, TurnStep::PrecombatMain),
            ME.can_activate(IDOL, false),
        ]),
];

/// "X is the number of tokens you created this turn": each token once, and not how often.
const COUNTED: &[Scenario] = &[
    Scenario::new("Thalisse counts a token that has died and one that is left")
        .interaction(&[FODDER, BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        // Tapped, so that nothing asks whether she attacks.
        .permanents(P0, &[Permanent::new(THALISSE).tapped()])
        .hand(P0, &[FODDER, BOLT])
        .actions(&[
            ME.casts(FODDER),
            Resolve,
            ME.casts(BOLT),
            ME.targets(GOBLIN),
            Resolve,
            ME.controls(GOBLIN, 1),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(SPIRIT, 2),
        ]),
    Scenario::new("Thalisse makes nothing in a turn when only an opponent created tokens")
        .interaction(&[ALARM])
        .permanents(P0, &[Permanent::new(THALISSE).tapped()])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[ALARM])
        .actions(&[
            THEM.casts(ALARM),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(SPIRIT, 0),
        ]),
];

/// "The number of cards that were put into your graveyard from your hand or library this turn."
const FROM_HAND_OR_LIBRARY: &[Scenario] = &[
    // The spell itself, and Mental Note, went to the graveyard from the stack.
    Scenario::new("Welcome the Dead counts two milled cards and the card it has you discard")
        .interaction(&[MILL])
        .battlefield(P0, &[ISLAND, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MILL, WELCOME])
        .library(P0, &[BEARS, BEARS, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(MILL),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 2),
            ME.casts(WELCOME),
            Resolve,
            ME.life(18),
            ME.controls(DRUID, 3),
            ME.tapped(DRUID, 3),
        ]),
    Scenario::new("Welcome the Dead doesn't count a creature that died")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP, BEARS])
        .hand(P0, &[BOLT, WELCOME])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.casts(WELCOME),
            Resolve,
            ME.controls(DRUID, 1),
        ]),
];

/// "If a player was dealt combat damage by a Zombie this turn."
const BY_A_ZOMBIE: &[Scenario] = &[
    Scenario::new("Lost Monarch mills and returns a creature after a Zombie's combat damage")
        .interaction(&[CORPSE])
        .battlefield(P0, &[MONARCH, CORPSE])
        .library(P0, &[BEARS, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.attacks_with(CORPSE),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            stack(1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Graveyard, ISLAND, 2),
        ]),
    Scenario::new("Lost Monarch does nothing in the third main phase of a turn")
        .interaction(&[CORPSE, ASSAULT])
        .battlefield(
            P0,
            &[MONARCH, CORPSE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[ASSAULT])
        .library(
            P0,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CORPSE),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, ISLAND, 3),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CORPSE),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            stack(0),
            ME.has(Zone::Graveyard, ISLAND, 3),
        ]),
    Scenario::new("Lost Monarch does nothing after the combat damage of another creature")
        .battlefield(P0, &[MONARCH, BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            stack(0),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
];

/// "Whenever an opponent activates an ability of a permanent that isn't a mana ability", once.
const OF_A_PERMANENT: &[Scenario] = &[
    Scenario::new("Wizened Mentor makes one Zombie for two abilities of an opponent's permanents")
        .interaction(&[STONE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MENTOR])
        .battlefield(P1, &[STONE, STONE, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            THEM.activates(STONE, 1),
            stack(2),
            Resolve,
            ME.controls(ZOMBIE, 1),
            Resolve,
            THEM.activates(STONE, 1),
            stack(1),
            Resolve,
            ME.controls(ZOMBIE, 1),
        ]),
    Scenario::new("Wizened Mentor ignores a card that an opponent cycles from their hand")
        .interaction(&[DISCIPLE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MENTOR])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[DISCIPLE])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            THEM.activates(DISCIPLE, 0),
            stack(1),
            Resolve,
            ME.controls(ZOMBIE, 0),
        ]),
];

/// "Whenever you cast a spell from your graveyard or activate an ability of a card in your
/// graveyard." The abilities whose cost moves their card are in the test module
/// `activated_in_graveyard`, since both oracles look for the card where the cost has put it.
const IN_YOUR_GRAVEYARD: &[Scenario] = &[
    Scenario::new("Neerdiv draws and grows as a spell with flashback is cast")
        .interaction(&[TWICE])
        .battlefield(P0, &[NEERDIV, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[TWICE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            Action::Cast {
                player: P0,
                card: TWICE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            stack(2),
            Resolve,
            ME.pt(NEERDIV, 3, 3),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Neerdiv draws and grows as a Skeleton's ability is activated in a graveyard")
        .interaction(&[SKELETON])
        .battlefield(P0, &[NEERDIV, SWAMP, SWAMP])
        .graveyard(P0, &[SKELETON])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(SKELETON, 0),
            stack(2),
            Resolve,
            ME.pt(NEERDIV, 3, 3),
            ME.has(Zone::Hand, ISLAND, 1),
            Resolve,
            ME.tapped(SKELETON, 1),
        ]),
    // Its cost exiles the card, and there is no ability on the stack.
    Scenario::new("Neerdiv draws and grows as a card in a graveyard is exiled for mana")
        .interaction(&[LANTERN, BOLT])
        .battlefield(P0, &[NEERDIV, ISLAND])
        .graveyard(P0, &[LANTERN])
        .hand(P0, &[BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.counters(NEERDIV, CounterKind::PlusOne, 1),
            ME.has(Zone::Exile, LANTERN, 1),
        ]),
    Scenario::new("Neerdiv ignores a spell cast from an opponent's graveyard")
        .interaction(&[PLUNDER, ALARM, TWICE])
        .battlefield(P0, &[NEERDIV, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[PLUNDER])
        .graveyard(P1, &[ALARM, TWICE])
        .actions(&[
            ME.casts(PLUNDER),
            ME.targets(ALARM),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, ALARM),
            stack(1),
            Resolve,
            ME.controls("Soldier Token", 2),
            ME.counters(NEERDIV, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Neerdiv ignores an ability of a permanent")
        .interaction(&[STONE])
        .battlefield(P0, &[NEERDIV, STONE, PLAINS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(STONE, 1),
            stack(1),
            Resolve,
            ME.counters(NEERDIV, CounterKind::PlusOne, 0),
        ]),
];

/// "Whenever another creature you control leaves the battlefield, if it didn't die": a token that is
/// returned to a hand has left without dying, and one that is destroyed has died.
const DIDNT_DIE: &[Scenario] =
    &[
        Scenario::new("Taeko grows as a token is returned to a hand and not as one dies")
            .interaction(&[FODDER, BOUNCE, BOLT])
            .battlefield(P0, &[TAEKO, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND])
            .hand(P0, &[FODDER, BOUNCE, BOLT])
            .library(P0, &[ISLAND])
            .actions(&[
                ME.casts(FODDER),
                Resolve,
                ME.casts(BOLT),
                ME.targets(GOBLIN),
                Resolve,
                stack(0),
                ME.casts(BOUNCE),
                ME.targets(GOBLIN),
                Resolve,
                stack(1),
                Resolve,
                ME.done_picking(),
                ME.counters(TAEKO, CounterKind::PlusOne, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (IDOL, ASKED),
    (THALISSE, COUNTED),
    (WELCOME, FROM_HAND_OR_LIBRARY),
    (MONARCH, BY_A_ZOMBIE),
    (MENTOR, OF_A_PERMANENT),
    (NEERDIV, IN_YOUR_GRAVEYARD),
    (TAEKO, DIDNT_DIE),
];
