//! Interactions between effects from different cards.

use vellum_card::{Colors, CounterKind, ManaColor, Subtype, Zone};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, P3, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names::{
    AUSTERE_COMMAND, CHAINS_OF_MEPHISTOPHELES, DAMPING_SPHERE, DEAFENING_CLARION, DIVINATION,
    DRESS_DOWN, FOREST, HALL_OF_TRIUMPH, ISLAND, JACE_VRYNS_PRODIGY, LEDGER_SHREDDER,
    LIGHTNING_BOLT, MAGUS_OF_THE_MOON, MANA_REFLECTION, MEMORIAL_TO_WAR, MEMORY_LAPSE,
    METALLURGEON, MOLDERVINE_CLOAK, MOUNTAIN, PAINTERS_SERVANT, PLAINS, PONDER, SHOW_AND_TELL,
    SLIMEFOOT_THE_STOWAWAY, SLIP_OUT_THE_BACK, URZAS_SAGA,
};
use crate::{names, props};

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SHOW_AND_TELL, &[HALL]),
    (DIVINATION, &[DREDGE]),
    (MEMORY_LAPSE, &[LAPSE]),
    (MEMORIAL_TO_WAR, &[SPHERE]),
    (AUSTERE_COMMAND, &[REGENERATION]),
    (SLIP_OUT_THE_BACK, &[CONNIVE]),
    (MAGUS_OF_THE_MOON, &[CHAPTERS]),
    (PAINTERS_SERVANT, &[LAYERS]),
    (DEAFENING_CLARION, &[LIFELINK]),
    (names::AJANIS_PRIDEMATE, &[PRIEST]),
    (PARIAH, &[SACRIFICES, IDENTITY, TRANSFORM, INDICATOR, IMAGE]),
    (SKYGUARD, &[TWICE, COPY, RETARGET]),
    (AMMIT, &[WALKER, BATTLE]),
    (names::ANIMATE_DEAD, &[SHROUD]),
    (WANDERINGS, &[SEARCH]),
    (WALL, &[SHIELD]),
    (SWORD, &[TWO_HITS]),
    (SIN, &[FRONT_FACE]),
    (UGIN, &[NO_SURCHARGE]),
    (CUTTER, &[EQUIP_IN_TIME]),
    (SHOT, &[NO_TARGETS]),
    (ULTIMA, &[BLIGHT]),
    (TURTLE, &[RETURN_FIRST, EXILE_FIRST]),
    (LEO, &[ILLEGAL_TARGET]),
    (YSHTOLA, &[ONE_DRAW]),
    (BALL, &[OTHER_OPPONENT]),
];

pub(crate) const HALL: Scenario =
    Scenario::new("Hall of Triumph chooses a color after both Show and Tell selections")
        .interaction(&[HALL_OF_TRIUMPH])
        .hand(P0, &[SHOW_AND_TELL, FOREST, MOUNTAIN])
        .battlefield(P0, &[ISLAND; 3])
        .hand(P1, &[HALL_OF_TRIUMPH])
        .actions(&[
            ME.casts(SHOW_AND_TELL),
            ME.picks_up_to(FOREST),
            THEM.picks_up_to(HALL_OF_TRIUMPH),
            THEM.chooses_color(Colors::GREEN),
            ME.controls(FOREST, 1),
            THEM.controls(HALL_OF_TRIUMPH, 1),
        ]);

// The first draw returns the Cloak without a discard. Chains replaces the second draw,
// and the discarded Cloak can replace the draw that Chains instructs the player to make.
const DREDGE: Scenario = Scenario::new("Divination can dredge the same Cloak twice through Chains")
    .interaction(&[CHAINS_OF_MEPHISTOPHELES, MOLDERVINE_CLOAK])
    .battlefield(P0, &[ISLAND, ISLAND, ISLAND, CHAINS_OF_MEPHISTOPHELES])
    .hand(P0, &[DIVINATION, PLAINS])
    .graveyard(P0, &[MOLDERVINE_CLOAK])
    .library(P0, &[ISLAND; 8])
    .actions(&[
        ME.casts(DIVINATION),
        Resolve,
        ME.picks_up_to(MOLDERVINE_CLOAK),
        ME.picks(MOLDERVINE_CLOAK),
        ME.picks_up_to(MOLDERVINE_CLOAK),
        ME.has(Zone::Hand, PLAINS, 1),
        ME.has(Zone::Hand, MOLDERVINE_CLOAK, 1),
        ME.has(Zone::Graveyard, ISLAND, 4),
    ]);

const LAPSE: Scenario = Scenario::new("Memory Lapse puts Ponder on top before Jace can exile it")
    .interaction(&[JACE_VRYNS_PRODIGY, PONDER])
    .permanents(
        P0,
        &[
            Permanent::new(JACE_VRYNS_PRODIGY).transformed(),
            Permanent::new(ISLAND),
        ],
    )
    .graveyard(P0, &[PONDER])
    .hand(P1, &[MEMORY_LAPSE])
    .battlefield(P1, &[ISLAND; 2])
    .actions(&[
        ME.activates("Jace, Telepath Unbound", 1),
        Resolve,
        ME.casts(PONDER),
        THEM.casts(MEMORY_LAPSE),
        ME.library_top(&[PONDER]),
    ]);

const SPHERE: Scenario =
    Scenario::new("Damping Sphere reduces Memorial to War's doubled red mana to one colorless")
        .interaction(&[MANA_REFLECTION, DAMPING_SPHERE])
        .battlefield(P0, &[MEMORIAL_TO_WAR, MANA_REFLECTION])
        .battlefield(P1, &[DAMPING_SPHERE])
        .actions(&[
            ME.activates(MEMORIAL_TO_WAR, 1),
            ME.mana(ManaColor::Colorless, 1),
            ME.mana(ManaColor::Red, 0),
        ]);

const REGENERATION: Scenario = Scenario::new(
    "Austere Command destroys Metallurgeon after its first mode uses up regeneration",
)
.interaction(&[METALLURGEON])
.hand(P0, &[AUSTERE_COMMAND])
.battlefield(P0, &[PLAINS; 6])
.battlefield(P1, &[METALLURGEON, PLAINS])
.actions(&[
    ME.casts(AUSTERE_COMMAND),
    ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
    ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
    THEM.activates(METALLURGEON, 0),
    advance_to(1, TurnStep::BeginningOfCombat),
    THEM.has(Zone::Graveyard, METALLURGEON, 1),
]);

const CONNIVE: Scenario =
    Scenario::new("A phased-out Ledger Shredder keeps only the counter from Slip Out the Back")
        .interaction(&[LEDGER_SHREDDER, LIGHTNING_BOLT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, props::VANILLA.card])
        .battlefield(P0, &[LEDGER_SHREDDER, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[SLIP_OUT_THE_BACK])
        .battlefield(P1, &[ISLAND])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(LIGHTNING_BOLT),
            ME.targets_player(THEM),
            THEM.casts(SLIP_OUT_THE_BACK),
            ME.picks(props::VANILLA.card),
            advance_to(3, TurnStep::Upkeep),
            ME.has(Zone::Graveyard, props::VANILLA.card, 1),
            ME.has(Zone::Hand, ISLAND, 1),
            THEM.life(14),
            ME.counters(LEDGER_SHREDDER, CounterKind::PlusOne, 1),
        ]);

const CHAPTERS: Scenario = Scenario::new(
    "Urza's Saga keeps its Construct ability and stops gaining lore under Magus of the Moon",
)
.interaction(&[URZAS_SAGA])
.hand(P0, &[URZAS_SAGA])
.battlefield(P0, &[MOUNTAIN; 2])
.hand(P1, &[MAGUS_OF_THE_MOON])
.battlefield(P1, &[MOUNTAIN; 3])
.library(P0, &[ISLAND; 4])
.library(P1, &[ISLAND; 4])
.actions(&[
    ME.plays(URZAS_SAGA),
    Resolve,
    advance_to(3, TurnStep::PrecombatMain),
    Resolve,
    ME.counters(URZAS_SAGA, CounterKind::Lore, 2),
    advance_to(4, TurnStep::PrecombatMain),
    THEM.casts(MAGUS_OF_THE_MOON),
    Resolve,
    advance_to(5, TurnStep::PrecombatMain),
    ME.has_subtype(URZAS_SAGA, Subtype::Mountain, true),
    ME.counters(URZAS_SAGA, CounterKind::Lore, 2),
    Action::activate_granted(P0, URZAS_SAGA, 1),
    Resolve,
    ME.controls("Construct Token", 1),
]);

const LAYERS: Scenario = Scenario::new("Painter's Servant colors itself blue through Dress Down")
    .interaction(&[DRESS_DOWN])
    .battlefield(P0, &[ISLAND; 4])
    .hand(P0, &[PAINTERS_SERVANT, DRESS_DOWN])
    .actions(&[
        ME.casts(PAINTERS_SERVANT),
        Resolve,
        ME.chooses_color(Colors::BLUE),
        ME.casts(DRESS_DOWN),
        Resolve,
        ME.colored(Zone::Battlefield, PAINTERS_SERVANT, Colors::BLUE),
        ME.colored(Zone::Battlefield, DRESS_DOWN, Colors::BLUE),
        ME.colored(Zone::Battlefield, ISLAND, Colors::BLUE),
    ]);

const LIFELINK: Scenario =
    Scenario::new("Slimefoot's death trigger deals damage with lifelink from Deafening Clarion")
        .interaction(&[SLIMEFOOT_THE_STOWAWAY])
        .hand(P0, &[DEAFENING_CLARION])
        .battlefield(
            P0,
            &[MOUNTAIN, PLAINS, PLAINS, PLAINS, SLIMEFOOT_THE_STOWAWAY],
        )
        .library(P0, &[PLAINS; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.activates(SLIMEFOOT_THE_STOWAWAY, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(DEAFENING_CLARION),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            ME.has(Zone::Graveyard, SLIMEFOOT_THE_STOWAWAY, 1),
            Resolve,
            ME.life(22),
            THEM.life(19),
        ]);

const PRIEST: Scenario =
    Scenario::new("Dwarven Priest gives Ajani's Pridemate one counter for two life")
        .interaction(&[names::DWARVEN_PRIEST])
        .battlefield(P0, &[names::AJANIS_PRIDEMATE])
        .battlefield(P1, &[names::AJANIS_PRIDEMATE])
        .permanents(P0, &[Permanent::new(PLAINS); 4])
        .hand(P0, &[names::DWARVEN_PRIEST])
        .actions(&[
            ME.casts(names::DWARVEN_PRIEST),
            Resolve,
            Resolve,
            ME.life(22),
            stack(1),
            Resolve,
            ME.counters(names::AJANIS_PRIDEMATE, CounterKind::PlusOne, 1),
            THEM.counters(names::AJANIS_PRIDEMATE, CounterKind::PlusOne, 0),
        ]);

const PARIAH: &str = names::AJANI_NACATL_PARIAH;
const AVENGER: &str = "Ajani, Nacatl Avenger";
const VANILLA: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;

// Deathgreeter must see the other opponent's sacrifice even though its controller
// chooses first and sacrifices Deathgreeter itself.
const SACRIFICES: Scenario =
    Scenario::new("Ajani's opponents choose in turn order and sacrifice together")
        .seats(3)
        .interaction(&[names::DEATHGREETER])
        .permanents(
            P0,
            &[Permanent::new(PARIAH)
                .transformed()
                .counters(CounterKind::Loyalty, 5)],
        )
        .battlefield(P1, &[VANILLA, names::DEATHGREETER])
        .battlefield(P2, &[FLIER, props::GREEN_CREATURE.card])
        .actions(&[
            ME.activates(AVENGER, 2),
            Resolve,
            THEM.chooses(DecisionKind::ChooseObject, VANILLA),
            THEM.controls(names::DEATHGREETER, 1),
            Player(P2).chooses(DecisionKind::ChooseObject, FLIER),
            THEM.has(Zone::Graveyard, names::DEATHGREETER, 1),
            Player(P2).has(Zone::Graveyard, props::GREEN_CREATURE.card, 1),
            Resolve,
            THEM.answers(DecisionKind::YesNo, Pick::Yes),
            THEM.life(21),
        ]);

const IDENTITY: Scenario = Scenario::new("Command Tower can produce red from Ajani's back face")
    .format(GameFormat::Commander)
    .interaction(&[names::COMMAND_TOWER, names::REKI_THE_HISTORY_OF_KAMIGAWA])
    .command_zone(P0, &[PARIAH])
    .command_zone(P1, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
    .battlefield(P0, &[names::COMMAND_TOWER])
    .actions(&[
        ME.activates(names::COMMAND_TOWER, 0),
        ME.chooses_color(Colors::RED),
        ME.tapped(names::COMMAND_TOWER, 1),
        ME.mana(ManaColor::Red, 1),
    ]);

const TRANSFORM: Scenario = Scenario::new("Waxing Moon transforms Ajani in place with no loyalty")
    .interaction(&[names::WINGS_OF_VELIS_VEL, names::WAXING_MOON])
    .battlefield(P0, &[PARIAH, ISLAND, ISLAND, FOREST, FOREST])
    .hand(P0, &[names::WINGS_OF_VELIS_VEL, names::WAXING_MOON])
    .actions(&[
        ME.casts(names::WINGS_OF_VELIS_VEL),
        Resolve,
        ME.has_subtype(PARIAH, Subtype::Werewolf, true),
        ME.casts(names::WAXING_MOON),
        ME.target_count(1),
        Resolve,
        ME.has(Zone::Graveyard, PARIAH, 1),
        ME.controls(AVENGER, 0),
    ]);

const INDICATOR: Scenario = Scenario::new("Ajani returns red and white when another Cat dies")
    .interaction(&[names::SAVANNAH_LIONS, names::FIRE_MAGIC])
    .battlefield(P0, &[PARIAH, names::SAVANNAH_LIONS, MOUNTAIN])
    .hand(P0, &[names::FIRE_MAGIC])
    .actions(&[
        ME.colored(Zone::Battlefield, PARIAH, Colors::WHITE),
        ME.casts(names::FIRE_MAGIC),
        Resolve,
        Resolve,
        ME.answers(DecisionKind::YesNo, Pick::Yes),
        ME.colored(Zone::Battlefield, AVENGER, Colors::RED.union(Colors::WHITE)),
    ]);

const IMAGE: Scenario =
    Scenario::new("Phantasmal Image copying Ajani stays in exile after a Cat dies")
        .interaction(&[names::PHANTASMAL_IMAGE, names::FIRE_MAGIC])
        .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN])
        .battlefield(P1, &[PARIAH])
        .hand(P0, &[names::PHANTASMAL_IMAGE, names::FIRE_MAGIC])
        .actions(&[
            ME.casts(names::PHANTASMAL_IMAGE),
            Resolve,
            ME.picks_up_to(PARIAH),
            Resolve,
            ME.controls("Cat Warrior Token", 1),
            ME.casts(names::FIRE_MAGIC),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::YesNo, Pick::Yes),
            ME.has(Zone::Exile, names::PHANTASMAL_IMAGE, 1),
            ME.controls(AVENGER, 0),
            THEM.controls(PARIAH, 1),
        ]);

const SKYGUARD: &str = names::AKROAN_SKYGUARD;
const TWICE: Scenario =
    Scenario::new("Common Bond targets Akroan Skyguard twice but triggers heroic once")
        .interaction(&[names::COMMON_BOND])
        .battlefield(P0, &[SKYGUARD, VANILLA, FOREST, PLAINS, PLAINS])
        .hand(P0, &[names::COMMON_BOND])
        .actions(&[
            ME.casts(names::COMMON_BOND),
            ME.targets(SKYGUARD),
            ME.targets(SKYGUARD),
            stack(2),
            Resolve,
            ME.counters(SKYGUARD, CounterKind::PlusOne, 1),
            Resolve,
            ME.counters(SKYGUARD, CounterKind::PlusOne, 3),
        ]);

const COPY: Scenario =
    Scenario::new("A copy of Giant Growth targeting Akroan Skyguard does not trigger heroic")
        .interaction(&[names::GIANT_GROWTH, names::FORK])
        .battlefield(P0, &[SKYGUARD, VANILLA, FOREST, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[names::GIANT_GROWTH, names::FORK])
        .actions(&[
            ME.casts(names::GIANT_GROWTH),
            ME.targets(VANILLA),
            ME.casts(names::FORK),
            Resolve,
            ME.targets(SKYGUARD),
            stack(2),
            Resolve,
            ME.pt(SKYGUARD, 4, 4),
            Resolve,
            ME.pt(VANILLA, 5, 4),
        ]);

const RETARGET: Scenario =
    Scenario::new("Redirecting Giant Growth to Akroan Skyguard does not trigger heroic")
        .interaction(&[names::GIANT_GROWTH, names::REDIRECT])
        .battlefield(P0, &[SKYGUARD, VANILLA, FOREST, ISLAND, ISLAND])
        .hand(P0, &[names::GIANT_GROWTH, names::REDIRECT])
        .actions(&[
            ME.casts(names::GIANT_GROWTH),
            ME.targets(VANILLA),
            ME.casts(names::REDIRECT),
            Resolve,
            ME.targets(SKYGUARD),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.counters(SKYGUARD, CounterKind::PlusOne, 0),
            ME.pt(SKYGUARD, 4, 4),
            ME.pt(VANILLA, 2, 1),
        ]);

const AMMIT: &str = names::AMMIT_ETERNAL;
const WALKER: Scenario =
    Scenario::new("Afflict costs a planeswalker's controller life through Glacial Chasm")
        .interaction(&[names::GLACIAL_CHASM])
        .battlefield(P0, &[AMMIT])
        .battlefield(
            P1,
            &[props::PLANESWALKER.card, names::GLACIAL_CHASM, VANILLA],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(AMMIT),
            ME.chooses(DecisionKind::AttackTarget, props::PLANESWALKER.card),
            THEM.chooses(DecisionKind::Blocker, VANILLA),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(17),
            THEM.has_loyalty(props::PLANESWALKER.card, 3),
            ME.life(20),
        ]);

const BATTLE: Scenario =
    Scenario::new("Afflict costs the battle's protector life when its controller attacks it")
        .interaction(&[names::INVASION_OF_ZENDIKAR])
        .battlefield(P0, &[AMMIT, names::INVASION_OF_ZENDIKAR])
        .battlefield(P1, &[VANILLA])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(AMMIT),
            ME.chooses(DecisionKind::AttackTarget, names::INVASION_OF_ZENDIKAR),
            THEM.chooses(DecisionKind::Blocker, VANILLA),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(17),
            ME.life(20),
            ME.counters(names::INVASION_OF_ZENDIKAR, CounterKind::Defense, 3),
        ]);

const SHROUD: Scenario =
    Scenario::new("Animate Dead returns and enchants Citanul Centaurs despite shroud")
        .interaction(&[names::CITANUL_CENTAURS])
        .hand(P0, &[names::ANIMATE_DEAD])
        .battlefield(P0, &[names::SWAMP; 2])
        .graveyard(P1, &[names::CITANUL_CENTAURS, VANILLA])
        .actions(&[
            ME.casts(names::ANIMATE_DEAD),
            ME.targets(names::CITANUL_CENTAURS),
            Resolve,
            Resolve,
            ME.controls(names::ANIMATE_DEAD, 1),
            ME.pt(names::CITANUL_CENTAURS, 5, 3),
        ]);

// Only the reflexive trigger needs a creature. The search still puts a land onto the battlefield.
const WANDERINGS: &str = names::PRISHES_WANDERINGS;
const SCOUT: &str = names::LOPORRIT_SCOUT;
const SEARCH: Scenario =
    Scenario::new("Prishe's Wanderings finds a land after Overkill kills the only creature")
        .interaction(&[SCOUT, names::OVERKILL])
        .battlefield(P0, &[SCOUT, FOREST, FOREST, FOREST])
        .hand(P0, &[WANDERINGS])
        .library(P0, &[ISLAND, PLAINS])
        .battlefield(P1, &[names::SWAMP; 3])
        .hand(P1, &[names::OVERKILL])
        .actions(&[
            ME.casts(WANDERINGS),
            THEM.casts(names::OVERKILL),
            ME.picks_up_to(ISLAND),
            ME.has(Zone::Graveyard, SCOUT, 1),
            ME.tapped(ISLAND, 1),
            stack(0),
        ]);

const WALL: &str = names::DEMON_WALL;
const SHIELD: Scenario =
    Scenario::new("A shield counter lets Demon Wall attack at its printed power")
        .permanents(P0, &[Permanent::new(WALL).counters(CounterKind::Shield, 1)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WALL),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]);

const SWORD: &str = names::BUSTER_SWORD;
const CYAN: &str = names::CYAN_VENGEFUL_SAMURAI;
const TWO_HITS: Scenario =
    Scenario::new("Cyan draws with Buster Sword in both combat damage steps")
        .interaction(&[CYAN])
        .battlefield(P0, &[SWORD, CYAN, PLAINS, PLAINS])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            ME.activates(SWORD, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CYAN),
            advance_to(1, TurnStep::FirstStrikeDamage),
            THEM.life(14),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(8),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 2),
        ]);

const SIN: &str = names::SIN_SPIRAS_PUNISHMENT;
const AWAKENING: &str = names::AGADEEMS_AWAKENING;
const FRONT_FACE: Scenario =
    Scenario::new("Sin leaves Agadeem's Awakening in the graveyard despite its land back face")
        .interaction(&[AWAKENING])
        .battlefield(P0, &[SIN])
        .graveyard(P0, &[AWAKENING])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SIN),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(13),
            ME.has(Zone::Graveyard, AWAKENING, 1),
            ME.has_cards(Zone::Exile, 0),
        ]);

const UGIN: &str = names::UGIN_EYE_OF_THE_STORMS;
const TERROR: &str = names::TERROR_OF_THE_PEAKS;
const NO_SURCHARGE: Scenario =
    Scenario::new("Ugin's cast trigger exiles Terror of the Peaks at no life cost")
        .interaction(&[TERROR])
        .battlefield(P0, &[PLAINS; 7])
        .hand(P0, &[UGIN])
        .battlefield(P1, &[TERROR])
        .actions(&[
            ME.casts(UGIN),
            ME.target_count(1),
            Resolve,
            THEM.has(Zone::Exile, TERROR, 1),
            ME.life(20),
            Resolve,
            ME.controls(UGIN, 1),
        ]);

const CUTTER: &str = names::CORI_STEEL_CUTTER;
const ILLNESS: &str = names::ILLNESS_IN_THE_RANKS;
const EQUIP_IN_TIME: Scenario =
    Scenario::new("Cori-Steel Cutter saves its Monk from Illness in the Ranks during resolution")
        .interaction(&[ILLNESS])
        .battlefield(P0, &[CUTTER, PLAINS, PLAINS])
        .battlefield(P1, &[ILLNESS])
        .hand(P0, &[props::EQUIPMENT.card; 2])
        .actions(&[
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            ME.casts(props::EQUIPMENT.card),
            Resolve,
            ME.yes(),
            Resolve,
            ME.token_pt("Monk Token", 1, 1),
        ]);

const SHOT: &str = names::DUAL_SHOT;
const NO_TARGETS: Scenario =
    Scenario::new("Dual Shot can leave both creatures untargeted and still trigger Guttersnipe")
        .interaction(&[names::GUTTERSNIPE])
        .battlefield(P0, &[names::GUTTERSNIPE, MOUNTAIN])
        .battlefield(P1, &[props::VANILLA.card])
        .hand(P0, &[SHOT])
        .actions(&[
            ME.casts(SHOT),
            ME.target_count(0),
            stack(2),
            Resolve,
            THEM.life(18),
            Resolve,
            THEM.controls(props::VANILLA.card, 1),
            ME.has(Zone::Graveyard, SHOT, 1),
        ]);

const ULTIMA: &str = names::ULTIMA_ORIGIN_OF_OBLIVION;
const BLIGHT: Scenario =
    Scenario::new("The Island stays blighted after Ultima leaves the battlefield")
        .interaction(&[names::SWORDS_TO_PLOWSHARES])
        .battlefield(P0, &[ULTIMA])
        .battlefield(P1, &[ISLAND, PLAINS])
        .hand(P1, &[names::SWORDS_TO_PLOWSHARES])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(ULTIMA),
            ME.targets(ISLAND),
            Resolve,
            ME.passes(),
            THEM.casts(names::SWORDS_TO_PLOWSHARES),
            ME.has(Zone::Exile, ULTIMA, 1),
            THEM.counters(ISLAND, CounterKind::Blight, 1),
            THEM.has_subtype(ISLAND, Subtype::Island, false),
        ]);

const TURTLE: &str = names::ANCIENT_ADAMANTOISE;
const GIFT: &str = names::GIFT_OF_IMMORTALITY;
const DOWNFALL: &str = names::HEROS_DOWNFALL;
const DIES: Scenario = Scenario::new("Ancient Adamantoise dies with Gift of Immortality")
    .interaction(&[GIFT, DOWNFALL])
    .hand(P0, &[GIFT, DOWNFALL])
    .battlefield(
        P0,
        &[
            TURTLE,
            PLAINS,
            PLAINS,
            PLAINS,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
        ],
    );
const RETURN_FIRST: Scenario = DIES
    .titled(
        "Gift returns Ancient Adamantoise before it can exile itself but it still makes Treasure",
    )
    .actions(&[
        ME.casts(GIFT),
        Resolve,
        ME.casts(DOWNFALL),
        Resolve,
        ME.chooses(DecisionKind::TriggerOrder, TURTLE),
        Resolve,
        Resolve,
        ME.controls(TURTLE, 1),
        ME.tapped("Treasure Token", 10),
        advance_to(1, TurnStep::End),
        Resolve,
        ME.controls(GIFT, 1),
    ]);
const EXILE_FIRST: Scenario = DIES
    .titled("Ancient Adamantoise exiles itself before Gift can return it")
    .actions(&[
        ME.casts(GIFT),
        Resolve,
        ME.casts(DOWNFALL),
        Resolve,
        ME.chooses(DecisionKind::TriggerOrder, GIFT),
        Resolve,
        Resolve,
        ME.has(Zone::Exile, TURTLE, 1),
        ME.tapped("Treasure Token", 10),
        advance_to(2, TurnStep::Upkeep),
        ME.has(Zone::Graveyard, GIFT, 1),
    ]);

const LEO: &str = names::GENERAL_LEO_CRISTOPHE;
const OOZE: &str = names::SCAVENGING_OOZE;
const ILLEGAL_TARGET: Scenario =
    Scenario::new("Scavenging Ooze removes General Leo's target and prevents all his counters")
        .interaction(&[OOZE])
        .hand(P0, &[LEO])
        .battlefield(P0, &[PLAINS; 5])
        .graveyard(P0, &[props::VANILLA.card])
        .battlefield(P1, &[OOZE, FOREST])
        .actions(&[
            ME.casts(LEO),
            Resolve,
            ME.target_count(1),
            THEM.activates(OOZE, 0),
            Resolve,
            ME.has(Zone::Exile, props::VANILLA.card, 1),
            ME.counters(LEO, CounterKind::PlusOne, 0),
        ]);

const YSHTOLA: &str = names::YSHTOLA_NIGHTS_BLESSED;
const ONE_DRAW: Scenario =
    Scenario::new("Y'shtola draws once when all three opponents lost four life")
        .seats(4)
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[DIVINATION])
        .battlefield(
            P0,
            &[YSHTOLA, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .hand(P0, &[DIVINATION; 2])
        .library(P0, &[PLAINS; 8])
        .actions(&[
            ME.casts(DIVINATION),
            Resolve,
            Resolve,
            ME.casts(DIVINATION),
            Resolve,
            Resolve,
            THEM.life(16),
            Player(P2).life(16),
            Player(P3).life(16),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, PLAINS, 5),
        ]);

const BALL: &str = names::BLITZBALL;
const HOUND: &str = names::ISAMARU_HOUND_OF_KONDA;
const OTHER_OPPONENT: Scenario = super::multiplayer::POD
    .titled("Blitzball draws two when one opponent's commander hits another opponent")
    .interaction(&[HOUND, super::multiplayer::URZA, super::multiplayer::REKI])
    .command_zone(P0, &[HOUND])
    .battlefield(P0, &[PLAINS])
    .library(P0, &[PLAINS; 3])
    .library(P2, &[ISLAND; 3])
    .battlefield(P1, &[BALL])
    .library(P1, &[ISLAND; 4])
    .actions(&[
        ME.casts(HOUND),
        Resolve,
        advance_to(4, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(HOUND),
        super::multiplayer::attacks(ME, Player(P2)),
        advance_to(4, TurnStep::PostcombatMain),
        Player(P2).life(38),
        THEM.has(Zone::Hand, ISLAND, 1),
        ME.passes(),
        THEM.activates(BALL, 1),
        THEM.has(Zone::Graveyard, BALL, 1),
        THEM.has(Zone::Hand, ISLAND, 3),
    ]);
