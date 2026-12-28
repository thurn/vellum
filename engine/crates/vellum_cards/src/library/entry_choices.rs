//! Choices made as a permanent enters whose results a continuous effect or a state trigger reads:
//! an Aura that copies the creature chosen as it entered ([`vellum_card::Modification::CopyEntryChoice`]),
//! a counter put on a permanent chosen as another enters
//! ([`vellum_card::Rewrite::PutCounterOnControlled`]), and lands with the chosen name that lose
//! their land types ([`vellum_card::Modification::LoseLandTypes`]).

use vellum_card::Colors;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ALTERATION: &str = names::METAMORPHIC_ALTERATION;
const FINESSE: &str = names::AURA_FINESSE;
const DISENCHANT: &str = names::DISENCHANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const EDICT: &str = names::CRUEL_EDICT;
/// "When this creature dies, create a 1/1 white Spirit creature token with flying."
const TRAVELER: &str = names::DOOMED_TRAVELER;
/// "As an additional cost to cast this spell, sacrifice a creature. Draw two cards."
const RITES: &str = names::VILLAGE_RITES;
const FODDER: &str = names::DRAGON_FODDER;
const GOBLIN: &str = "Goblin Token";
#[cfg(test)]
const COUNTERPART: &str = names::CACKLING_COUNTERPART;
const RIPPLE: &str = names::REALITY_RIPPLE;
const STALKER: &str = names::INVISIBLE_STALKER;
const MUTAVAULT: &str = names::MUTAVAULT;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 3/3.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
/// A 3/1 with flying.
const FLIER: &str = props::FLIER.card;

/// P0 controls a 2/2 and has Metamorphic Alteration to cast on it, and P1 controls a 3/1 flier.
const ALTERED: Scenario = Scenario::new("altered")
    .battlefield(P0, &[ISLAND, ISLAND, ISLAND, MOUNTAIN, PLAINS, BEARS])
    .battlefield(P1, &[FLIER])
    .library(P0, &[ISLAND, ISLAND, ISLAND])
    .library(P1, &[ISLAND, ISLAND, ISLAND]);

/// Metamorphic Alteration makes the enchanted creature a copy of the creature chosen as it
/// entered, as that one was then.
const COPIES: &[Scenario] = &[
    // Ruling: "If the copiable values of the chosen creature change later, or if that creature
    // leaves the battlefield, the enchanted creature's characteristics are unaffected."
    ALTERED
        .titled("Metamorphic Alteration keeps the chosen creature's values once it has died")
        .interaction(&[EDICT])
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP, BEARS])
        .hand(P0, &[ALTERATION, EDICT])
        .actions(&[
            ME.casts(ALTERATION),
            ME.targets(BEARS),
            Resolve,
            ME.picks(FLIER),
            // The choice uses no stack.
            stack(0),
            ME.controls(BEARS, 0),
            ME.controls(FLIER, 1),
            ME.casts(EDICT),
            Resolve,
            THEM.controls(FLIER, 0),
            ME.controls(FLIER, 1),
            ME.pt(FLIER, 3, 1),
        ]),
    ALTERED
        .titled("Metamorphic Alteration chooses a creature with hexproof")
        .interaction(&[STALKER])
        .battlefield(P1, &[STALKER])
        .hand(P0, &[ALTERATION])
        .actions(&[
            ME.casts(ALTERATION),
            Resolve,
            ME.picks(STALKER),
            ME.controls(STALKER, 1),
            ME.controls(BEARS, 0),
            ME.pt(STALKER, 1, 1),
        ]),
    // Ruling: "Metamorphic Alteration can cause a creature to become a copy of itself."
    ALTERED
        .titled("Metamorphic Alteration may copy the creature it enchants")
        .permanents(
            P0,
            &[Permanent::new(WOLF).counters(CounterKind::PlusOne, 1)],
        )
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[FLIER])
        .hand(P0, &[ALTERATION])
        .actions(&[
            ME.casts(ALTERATION),
            ME.targets(WOLF),
            Resolve,
            ME.picks(WOLF),
            ME.controls(WOLF, 1),
            ME.controls(ALTERATION, 1),
            ME.pt(WOLF, 4, 4),
        ]),
    ALTERED
        .titled("A creature is itself again once Metamorphic Alteration leaves it")
        .interaction(&[DISENCHANT])
        .hand(P0, &[ALTERATION, DISENCHANT])
        .actions(&[
            ME.casts(ALTERATION),
            ME.targets(BEARS),
            Resolve,
            ME.picks(FLIER),
            ME.pt(FLIER, 3, 1),
            ME.casts(DISENCHANT),
            Resolve,
            ME.controls(FLIER, 0),
            ME.controls(BEARS, 1),
            ME.pt(BEARS, 2, 2),
        ]),
    ALTERED
        .titled("Metamorphic Alteration moved to another creature copies the same choice there")
        .interaction(&[FINESSE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BEARS, WOLF])
        .hand(P0, &[ALTERATION, FINESSE])
        .actions(&[
            ME.casts(ALTERATION),
            ME.targets(BEARS),
            Resolve,
            ME.picks(FLIER),
            ME.controls(WOLF, 1),
            ME.casts(FINESSE),
            ME.targets(WOLF),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(WOLF, 0),
            ME.controls(FLIER, 1),
            ME.pt(BEARS, 2, 2),
        ]),
    // Ruling: "If the chosen creature is copying something else ..., then the enchanted creature
    // becomes a copy of whatever the chosen creature copied."
    ALTERED
        .titled("A second Metamorphic Alteration on a creature replaces the first")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, PLAINS, PLAINS, BEARS])
        .battlefield(P1, &[FLIER, WOLF])
        .hand(P0, &[ALTERATION, ALTERATION])
        .actions(&[
            ME.casts(ALTERATION),
            ME.targets(BEARS),
            Resolve,
            ME.picks(FLIER),
            ME.controls(FLIER, 1),
            ME.casts(ALTERATION),
            ME.targets(FLIER),
            Resolve,
            ME.picks(WOLF),
            ME.controls(FLIER, 0),
            ME.controls(WOLF, 1),
            ME.pt(WOLF, 3, 3),
        ]),
    // Ruling: "This causes Metamorphic Alteration to be illegally attached, and it's put into its
    // owner's graveyard. The previously enchanted creature returns to being itself."
    ALTERED
        .titled("Metamorphic Alteration falls off a creature that copies an animated land")
        .interaction(&[MUTAVAULT])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BEARS, MUTAVAULT])
        .hand(P0, &[ALTERATION])
        .actions(&[
            ME.activates(MUTAVAULT, 1),
            Resolve,
            ME.casts(ALTERATION),
            ME.targets(BEARS),
            Resolve,
            ME.picks(MUTAVAULT),
            ME.has(Zone::Graveyard, ALTERATION, 1),
            ME.controls(BEARS, 1),
            ME.controls(MUTAVAULT, 1),
        ]),
    // CR 702.26g: "When a permanent phases out, any Auras, Equipment, or Fortifications attached
    // to that permanent phase out at the same time."
    ALTERED
        .titled("A creature that phases in with Metamorphic Alteration is a copy again")
        .interaction(&[RIPPLE])
        .hand(P0, &[ALTERATION, RIPPLE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, BEARS])
        .actions(&[
            ME.casts(ALTERATION),
            ME.targets(BEARS),
            Resolve,
            ME.picks(FLIER),
            ME.casts(RIPPLE),
            ME.targets(FLIER),
            Resolve,
            ME.controls(FLIER, 0),
            ME.controls(ALTERATION, 0),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            ME.controls(ALTERATION, 1),
            ME.controls(FLIER, 1),
            ME.controls(BEARS, 0),
            ME.pt(FLIER, 3, 1),
        ]),
    // Ruling: "The enchanted creature will be a copy of the chosen creature as it dies, so any
    // "when this creature dies" abilities it gains from the copy effect will trigger."
    ALTERED
        .titled("A creature that Metamorphic Alteration makes a copy dies as that copy")
        .interaction(&[TRAVELER, RITES])
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, BEARS])
        .battlefield(P1, &[TRAVELER])
        .hand(P0, &[ALTERATION, RITES])
        .actions(&[
            ME.casts(ALTERATION),
            ME.targets(BEARS),
            Resolve,
            ME.picks(TRAVELER),
            ME.casts(RITES),
            Resolve,
            Resolve,
            ME.controls("Spirit Token", 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, ALTERATION, 1),
        ]),
    // Ruling: "The enchanted creature doesn't become a token in this case.", and an enchanted token
    // is still one that ceases to exist.
    ALTERED
        .titled("A token that Metamorphic Alteration makes a copy dies as that copy")
        .interaction(&[TRAVELER, RITES, FODDER])
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[TRAVELER])
        .hand(P0, &[ALTERATION, RITES, FODDER])
        .actions(&[
            ME.casts(FODDER),
            Resolve,
            ME.casts(ALTERATION),
            ME.targets(GOBLIN),
            Resolve,
            ME.picks(TRAVELER),
            ME.controls(GOBLIN, 1),
            ME.controls(TRAVELER, 1),
            ME.casts(RITES),
            ME.picks(TRAVELER),
            Resolve,
            Resolve,
            ME.controls("Spirit Token", 1),
            ME.controls(GOBLIN, 1),
            ME.has(Zone::Graveyard, TRAVELER, 0),
            ME.has(Zone::Graveyard, ALTERATION, 1),
        ]),
];

/// An enchanted token copy keeps only its own copy effect as it dies. It is no oracle's: a script
/// cannot say which of two creatures with one name is sacrificed, and `XMage` takes the token first.
#[cfg(test)]
pub(crate) const TOKEN_COPY_DIES: Scenario = ALTERED
    .titled("A token copy that Metamorphic Alteration changed dies once")
    .interaction(&[COUNTERPART, RITES])
    .battlefield(
        P0,
        &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, WOLF],
    )
    // Village Rites draws four cards.
    .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
    .hand(P0, &[COUNTERPART, RITES, RITES, ALTERATION])
    .actions(&[
        ME.casts(COUNTERPART),
        Resolve,
        ME.controls(WOLF, 2),
        ME.casts(RITES),
        ME.picks(WOLF),
        Resolve,
        // The card, so the token is left.
        ME.has(Zone::Graveyard, WOLF, 1),
        ME.casts(ALTERATION),
        ME.targets(WOLF),
        Resolve,
        ME.picks(FLIER),
        ME.token_pt(FLIER, 3, 1),
        ME.casts(RITES),
        Resolve,
        ME.controls(FLIER, 0),
        ME.controls(WOLF, 0),
        ME.has(Zone::Graveyard, WOLF, 1),
        ME.has(Zone::Graveyard, ALTERATION, 1),
    ]);

const LICH: &str = names::PHYLACTERY_LICH;
const SHATTER: &str = names::SHATTER;
const SCIMITAR: &str = props::EQUIPMENT.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const STEAL: &str = names::STEAL_ARTIFACT;
const PHYLACTERY: CounterKind = CounterKind::Phylactery;

/// P0 has Phylactery Lich to cast.
const SWAMPS: Scenario = Scenario::new("lich")
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
    .hand(P0, &[LICH]);

/// Phylactery Lich puts its counter on an artifact as it enters, and is sacrificed once its
/// controller has no permanent with such a counter.
const PHYLACTERIES: &[Scenario] = &[
    SWAMPS
        .titled("Phylactery Lich puts its counter on the chosen artifact as it enters")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SCIMITAR, THOPTER, BEARS])
        .battlefield(P1, &[SCIMITAR])
        .actions(&[
            ME.casts(LICH),
            Resolve,
            // Not the Bears, nor the other player's artifact.
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(THOPTER),
            stack(0),
            ME.counters(THOPTER, PHYLACTERY, 1),
            ME.counters(SCIMITAR, PHYLACTERY, 0),
            ME.controls(LICH, 1),
            ME.pt(LICH, 5, 5),
        ]),
    // Ruling: "If you control no artifacts as Phylactery Lich enters the battlefield, its first
    // ability won't do anything."
    SWAMPS
        .titled("Phylactery Lich with no artifact is sacrificed")
        .battlefield(P1, &[SCIMITAR])
        .actions(&[
            ME.casts(LICH),
            Resolve,
            ME.controls(LICH, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, LICH, 1),
            THEM.counters(SCIMITAR, PHYLACTERY, 0),
        ]),
    // Ruling: "Phylactery Lich's last ability checks your permanents for any phylactery counters,
    // not just the specific one that it caused you to put on an artifact."
    SWAMPS
        .titled("Two Phylactery Liches share the last phylactery and are sacrificed with it")
        .interaction(&[SHATTER])
        .battlefield(
            P0,
            &[
                SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                SCIMITAR, THOPTER,
            ],
        )
        .hand(P0, &[LICH, LICH, SHATTER, SHATTER])
        .actions(&[
            ME.casts(LICH),
            Resolve,
            ME.picks(THOPTER),
            ME.casts(LICH),
            Resolve,
            ME.picks(SCIMITAR),
            ME.casts(SHATTER),
            ME.targets(THOPTER),
            Resolve,
            stack(0),
            ME.controls(LICH, 2),
            ME.casts(SHATTER),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, LICH, 2),
        ]),
    SWAMPS
        .titled("Phylactery Lich is sacrificed once another player controls its phylactery")
        .interaction(&[STEAL])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SCIMITAR])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[STEAL])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(LICH),
            Resolve,
            ME.counters(SCIMITAR, PHYLACTERY, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STEAL),
            Resolve,
            THEM.counters(SCIMITAR, PHYLACTERY, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, LICH, 1),
        ]),
];

const MOON: &str = names::ALPINE_MOON;
const TUNDRA: &str = props::NONBASIC_LAND.card;
const TEMPLE: &str = names::TEMPLE_OF_MYSTERY;
const SEAT: &str = names::SEAT_OF_THE_SYNOD;

/// P0 has Alpine Moon to cast.
const MOONLIT: Scenario = Scenario::new("moon")
    .battlefield(P0, &[MOUNTAIN])
    .hand(P0, &[MOON])
    .library(P0, &[ISLAND, ISLAND])
    .library(P1, &[ISLAND, ISLAND]);

/// Alpine Moon takes the land types and the abilities of opponents' lands with the chosen name and
/// lets them tap for mana of any color.
const NAMED: &[Scenario] = &[
    MOONLIT
        .titled("Alpine Moon changes an opponent's land and not its controller's")
        .battlefield(P0, &[MOUNTAIN, TUNDRA])
        .battlefield(P1, &[TUNDRA, ISLAND])
        .actions(&[
            ME.casts(MOON),
            Resolve,
            ME.names(TUNDRA),
            THEM.has_subtype(TUNDRA, vellum_card::Subtype::Island, false),
            THEM.has_subtype(TUNDRA, vellum_card::Subtype::Plains, false),
            THEM.has_subtype(ISLAND, vellum_card::Subtype::Island, true),
            ME.has_subtype(TUNDRA, vellum_card::Subtype::Island, true),
        ]),
    MOONLIT
        .titled("A land Alpine Moon named taps for a color it could not make")
        .interaction(&[BOLT])
        .battlefield(P1, &[TUNDRA])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(MOON),
            Resolve,
            ME.names(TUNDRA),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
        ]),
    // Ruling: "If an affected land has an ability that causes it to enter the battlefield tapped,
    // it will lose that ability before it applies.", and "when" it enters.
    MOONLIT
        .titled("A land Alpine Moon named that enters later enters untapped and triggers nothing")
        .interaction(&[TEMPLE])
        .hand(P1, &[TEMPLE])
        .actions(&[
            ME.casts(MOON),
            Resolve,
            ME.names(TEMPLE),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.plays(TEMPLE),
            stack(0),
            THEM.controls(TEMPLE, 1),
            THEM.tapped(TEMPLE, 0),
        ]),
    // Ruling: "It won't remove the artifact card type from an artifact land".
    MOONLIT
        .titled("An artifact land Alpine Moon named is still an artifact")
        .interaction(&[SEAT, SHATTER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[SEAT])
        .hand(P0, &[MOON, SHATTER])
        .actions(&[
            ME.casts(MOON),
            Resolve,
            ME.names(SEAT),
            ME.casts(SHATTER),
            Resolve,
            THEM.has(Zone::Graveyard, SEAT, 1),
        ]),
    Scenario::new("Alpine Moon changes the named lands of each of two opponents")
        .seats(3)
        .interaction(&[
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[TUNDRA])
        .battlefield(P2, &[TUNDRA])
        .hand(P0, &[MOON])
        .actions(&[
            ME.casts(MOON),
            Resolve,
            ME.names(TUNDRA),
            THEM.has_subtype(TUNDRA, vellum_card::Subtype::Island, false),
            Player(P2).has_subtype(TUNDRA, vellum_card::Subtype::Island, false),
        ]),
];

const GRIMDANCER: &str = names::GRIMDANCER;

/// Grimdancer's controller chooses two different kinds of counter as it enters, and it has one
/// of each and neither a second of one nor any of the third.
const TWO_COUNTERS: &[Scenario] = &[
    Scenario::new("Grimdancer enters with two different counters")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[GRIMDANCER])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(GRIMDANCER),
            Resolve,
            ME.chooses_counter(CounterKind::Menace),
            ME.chooses_counter(CounterKind::Lifelink),
            ME.counters(GRIMDANCER, CounterKind::Menace, 1),
            ME.counters(GRIMDANCER, CounterKind::Lifelink, 1),
            ME.counters(GRIMDANCER, CounterKind::Deathtouch, 0),
        ]),
];

const BLUFF: &str = names::THRIVING_BLUFF;
const UNSUMMON: &str = names::UNSUMMON;
const WALL: &str = names::WALL_OF_STONE;

/// Thriving Bluff's controller chooses a color other than red, and the land then makes it.
const OTHER_COLOR: &[Scenario] = &[Scenario::new("Thriving Bluff makes the color chosen")
    .interaction(&[UNSUMMON, WALL])
    .battlefield(P0, &[WALL])
    .hand(P0, &[BLUFF, UNSUMMON])
    .library(P0, &[ISLAND, ISLAND])
    .library(P1, &[ISLAND, ISLAND])
    .actions(&[
        ME.plays(BLUFF),
        ME.chooses_color(Colors::BLUE),
        ME.tapped(BLUFF, 1),
        advance_to(3, TurnStep::PrecombatMain),
        // The only creature is the one target.
        ME.casts(UNSUMMON),
        Resolve,
        ME.has(Zone::Hand, WALL, 1),
    ])];

/// The scenarios of each card, by its name.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ALTERATION, COPIES),
    (LICH, PHYLACTERIES),
    (MOON, NAMED),
    (GRIMDANCER, TWO_COUNTERS),
    (BLUFF, OTHER_COLOR),
];
