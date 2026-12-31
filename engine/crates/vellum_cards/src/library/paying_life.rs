//! Rules about paying life for spells and abilities: life paid for a spell to cost fewer symbols of
//! a color, as each Defiler of Dominaria United says, life that can't be paid for spells and
//! abilities, as Karn's Sylex says, nor nonland permanents sacrificed for them, as Yasharn,
//! Implacable Earth says, and life that mana abilities cost beside {T}, as Thran Portal says.
//!
//! See [CR 118.8]: "Some spells and abilities have additional costs." See [CR 601.2f]: "The total
//! cost is the mana cost or alternative cost (as determined in rule 601.2b), plus all additional
//! costs and cost increases, and minus all cost reductions." See [CR 118.3]: "A player can't pay a
//! cost without having the necessary resources to pay it fully."
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
//! [CR 118.8]: https://yawgatog.com/resources/magic-rules/#R1188
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f

use vellum_card::{Colors, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{Assertion, ME, Resolve, THEM, advance_to};

use crate::names;
use crate::tokens::TREASURE_TOKEN;

const DREAMS: &str = names::DEFILER_OF_DREAMS;
const FAITH: &str = names::DEFILER_OF_FAITH;
const FLESH: &str = names::DEFILER_OF_FLESH;
const VIGOR: &str = names::DEFILER_OF_VIGOR;
const SYLEX: &str = names::KARNS_SYLEX;
const PORTAL: &str = names::THRAN_PORTAL;
const KRRIK: &str = names::KRRIK_SON_OF_YAWGMOTH;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;
const RANGER: &str = names::NORWOOD_RANGER;
const WARRIOR: &str = names::ELVISH_WARRIOR;
const MERFOLK: &str = names::MERFOLK_OF_THE_PEARL_TRIDENT;
const ELEMENTAL: &str = names::AIR_ELEMENTAL;
const WATCHWOLF: &str = names::WATCHWOLF;
const CACKLER: &str = names::RAKDOS_CACKLER;
const THOPTER: &str = names::SPINED_THOPTER;
const TRINISPHERE: &str = names::TRINISPHERE;
const BEARS: &str = names::GRIZZLY_BEARS;
const SHADE: &str = names::DREAD_SHADE;
const DISMEMBER: &str = names::DISMEMBER;
const FORCE: &str = names::FORCE_OF_WILL;
const GREED: &str = names::GREED;
const CONFLUENCE: &str = names::MANA_CONFLUENCE;
const FOUNTAIN: &str = names::HALLOWED_FOUNTAIN;
const LANTERN: &str = names::CHROMATIC_LANTERN;
const RITUAL: &str = names::DARK_RITUAL;

/// How many times `ME` pays 2 life.
const fn paying(times: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: times })
}

/// Whether `ME` can cast `card` now. They have a land to play too, as a player with nothing to do has
/// no decision to read.
const fn can_cast(card: &'static str, available: bool) -> Action {
    Action::Assert {
        assertion: Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card,
            available,
        },
    }
}

/// One Defiler: what it offers, to which spells and how often.
const ONE: &[Scenario] = &[
    Scenario::new("Defiler of Dreams casts a blue creature for 2 life with no lands")
        .interaction(&[MERFOLK])
        .battlefield(P0, &[DREAMS])
        .hand(P0, &[MERFOLK])
        .library(P0, &[BEARS, FOREST])
        .actions(&[
            ME.casts(MERFOLK),
            ME.life(18),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            Resolve,
            ME.controls(MERFOLK, 1),
        ]),
    // Ruling: "You may only pay the additional cost once per permanent spell."
    Scenario::new("Defiler of Dreams takes one of Air Elemental's two blue symbols")
        .interaction(&[ELEMENTAL])
        .battlefield(P0, &[DREAMS, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[ELEMENTAL])
        .actions(&[ME.casts(ELEMENTAL), ME.life(18), ME.tapped(ISLAND, 4)]),
    Scenario::new("three lands are too few for Air Elemental with one Defiler of Dreams")
        .interaction(&[ELEMENTAL])
        .battlefield(P0, &[DREAMS, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[ELEMENTAL, ISLAND])
        .actions(&[can_cast(ELEMENTAL, false)]),
    Scenario::new("Defiler of Dreams leaves Air Elemental to be paid with mana alone")
        .interaction(&[ELEMENTAL])
        .battlefield(P0, &[DREAMS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[ELEMENTAL])
        .actions(&[
            ME.casts(ELEMENTAL),
            paying(0),
            ME.life(20),
            ME.tapped(ISLAND, 5),
        ]),
    // "This effect reduces only the amount of blue mana you pay."
    Scenario::new("Defiler of Dreams takes no generic mana for the life")
        .battlefield(P0, &[DREAMS, ISLAND])
        .hand(P0, &[BEARS, ISLAND])
        .actions(&[can_cast(BEARS, false)]),
    // The symbol is asked about as a Phyrexian one first, and what is left is blue mana.
    Scenario::new("Defiler of Dreams takes a Phyrexian symbol left for mana")
        .interaction(&[THOPTER])
        .battlefield(P0, &[DREAMS, FOREST, FOREST])
        .hand(P0, &[THOPTER])
        .actions(&[
            ME.casts(THOPTER),
            paying(0),
            ME.life(18),
            ME.tapped(FOREST, 2),
        ]),
    Scenario::new("a player with 1 life has none for Defiler of Dreams")
        .interaction(&[MERFOLK])
        .life(P0, 1)
        .battlefield(P0, &[DREAMS])
        .hand(P0, &[MERFOLK, ISLAND])
        .actions(&[can_cast(MERFOLK, false)]),
    Scenario::new("an opponent's Defiler of Dreams takes nothing off")
        .interaction(&[MERFOLK])
        .battlefield(P1, &[DREAMS])
        .hand(P0, &[MERFOLK, ISLAND])
        .actions(&[can_cast(MERFOLK, false)]),
];

/// Several of them, and beside other rules about costs.
const SEVERAL: &[Scenario] = &[
    Scenario::new("two Defilers of Dreams take both of Air Elemental's blue symbols")
        .interaction(&[ELEMENTAL])
        .battlefield(P0, &[DREAMS, DREAMS, FOREST, FOREST, FOREST])
        .hand(P0, &[ELEMENTAL])
        // Each Defiler draws a card.
        .library(P0, &[FOREST, FOREST, FOREST])
        .actions(&[ME.casts(ELEMENTAL), ME.life(16), ME.tapped(FOREST, 3)]),
    Scenario::new("two Defilers of Dreams each take life for a spell with one symbol")
        .interaction(&[MERFOLK])
        .battlefield(P0, &[DREAMS, DREAMS])
        .hand(P0, &[MERFOLK])
        // Each Defiler draws a card.
        .library(P0, &[FOREST, FOREST, FOREST])
        .actions(&[ME.casts(MERFOLK), paying(2), ME.life(16)]),
    // The minimum applies after the reduction, so the spell still costs three mana.
    Scenario::new("Defiler of Dreams takes the blue symbol of a spell under Trinisphere")
        .interaction(&[TRINISPHERE, MERFOLK])
        .battlefield(P0, &[DREAMS, TRINISPHERE, FOREST, FOREST, FOREST])
        .hand(P0, &[MERFOLK])
        .actions(&[ME.casts(MERFOLK), ME.life(18), ME.tapped(FOREST, 3)]),
    Scenario::new("two lands are too few under Trinisphere whatever Defiler of Dreams takes")
        .interaction(&[TRINISPHERE, MERFOLK])
        .battlefield(P0, &[DREAMS, TRINISPHERE, ISLAND, ISLAND])
        .hand(P0, &[MERFOLK, ISLAND])
        .actions(&[can_cast(MERFOLK, false)]),
];

/// Defiler of Flesh, with hybrid symbols, spells it says nothing of and K'rrik.
const BLACK: &[Scenario] = &[
    Scenario::new("Defiler of Flesh takes a hybrid symbol with a black half")
        .interaction(&[CACKLER])
        .battlefield(P0, &[FLESH])
        .hand(P0, &[CACKLER])
        .actions(&[ME.casts(CACKLER), ME.life(18), Resolve, ME.pt(FLESH, 5, 5)]),
    Scenario::new("Defiler of Flesh does nothing for a black instant")
        .interaction(&[RITUAL])
        .battlefield(P0, &[FLESH])
        .hand(P0, &[RITUAL, ISLAND])
        .actions(&[can_cast(RITUAL, false)]),
    // K'rrik's rule pays the same life for the same symbols, so one question covers both.
    Scenario::new("K'rrik and Defiler of Flesh pay for Dread Shade's three symbols")
        .interaction(&[KRRIK, SHADE])
        .battlefield(P0, &[KRRIK, FLESH])
        .hand(P0, &[SHADE])
        .actions(&[ME.casts(SHADE), ME.life(14)]),
];

/// Defilers of two colors.
const TWO_COLORS: &[Scenario] = &[
    Scenario::new("Defilers of two colors each take a symbol of Watchwolf")
        .interaction(&[VIGOR])
        .battlefield(P0, &[FAITH, VIGOR])
        .hand(P0, &[WATCHWOLF])
        .actions(&[ME.casts(WATCHWOLF), ME.life(16)]),
    Scenario::new("one of two Defilers' payments is made for Watchwolf")
        .interaction(&[VIGOR])
        .battlefield(P0, &[FAITH, VIGOR, PLAINS, FOREST])
        .hand(P0, &[WATCHWOLF])
        .actions(&[
            ME.casts(WATCHWOLF),
            paying(0),
            paying(1),
            ME.life(18),
            ME.tapped(PLAINS, 1),
            ME.tapped(FOREST, 0),
        ]),
];

/// Karn's Sylex and each way a spell or an ability has a player pay life.
const BARRED: &[Scenario] = &[
    Scenario::new("Karn's Sylex leaves Dismember's Phyrexian symbols to mana")
        .interaction(&[DISMEMBER])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[SYLEX, BEARS])
        .hand(P0, &[DISMEMBER])
        .actions(&[ME.casts(DISMEMBER), ME.life(20), ME.tapped(SWAMP, 3)]),
    Scenario::new("Karn's Sylex keeps Dismember from being cast for life")
        .interaction(&[DISMEMBER])
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[SYLEX, BEARS])
        .hand(P0, &[DISMEMBER, ISLAND])
        .actions(&[can_cast(DISMEMBER, false)]),
    // Ruling: "If a spell or an activated ability that isn't a mana ability has a cost that requires
    // a player to pay life, that spell or ability can't be cast or activated."
    Scenario::new("Karn's Sylex stops its controller's Greed")
        .interaction(&[GREED])
        .battlefield(P0, &[SYLEX, GREED, SWAMP])
        .actions(&[ME.can_activate(GREED, false)]),
    Scenario::new("Karn's Sylex stops Force of Will's alternative cost")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[FORCE, MERFOLK])
        .battlefield(P0, &[SYLEX])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P0, &[FORCE, MERFOLK])
        .hand(P1, &[BEARS])
        .actions(&[THEM.casts(BEARS), can_cast(FORCE, false)]),
    Scenario::new("Karn's Sylex stops what Defiler of Dreams offers")
        .interaction(&[DREAMS, MERFOLK])
        .battlefield(P0, &[SYLEX, DREAMS])
        .hand(P0, &[MERFOLK, ISLAND])
        .actions(&[can_cast(MERFOLK, false)]),
    Scenario::new("Karn's Sylex stops K'rrik's life from paying for a spell")
        .interaction(&[KRRIK, RITUAL])
        .battlefield(P0, &[SYLEX, KRRIK])
        .hand(P0, &[RITUAL, ISLAND])
        .actions(&[can_cast(RITUAL, false)]),
];

/// What Karn's Sylex leaves alone.
const NOT_BARRED: &[Scenario] = &[
    Scenario::new("Karn's Sylex lets a mana ability take life for a spell")
        .interaction(&[CONFLUENCE, MERFOLK])
        .battlefield(P0, &[SYLEX, CONFLUENCE])
        .hand(P0, &[MERFOLK])
        .actions(&[ME.casts(MERFOLK), ME.life(19), ME.tapped(CONFLUENCE, 1)]),
    // Ruling: "Other things may still cause players to pay life, such as a resolving spell or
    // ability."
    Scenario::new("Karn's Sylex lets Hallowed Fountain enter untapped for 2 life")
        .interaction(&[FOUNTAIN])
        .battlefield(P0, &[SYLEX])
        .hand(P0, &[FOUNTAIN])
        .actions(&[
            ME.plays(FOUNTAIN),
            ME.yes(),
            ME.life(18),
            ME.tapped(FOUNTAIN, 0),
        ]),
];

/// Thran Portal's mana abilities.
const PORTALS: &[Scenario] = &[
    Scenario::new("Thran Portal's mana for a blue spell costs 1 life")
        .interaction(&[MERFOLK])
        .hand(P0, &[PORTAL, MERFOLK])
        .actions(&[
            ME.plays(PORTAL),
            ME.chooses_named("Island"),
            ME.life(20),
            ME.casts(MERFOLK),
            ME.life(19),
            ME.tapped(PORTAL, 1),
        ]),
    Scenario::new("Karn's Sylex lets Thran Portal's mana cost its life")
        .interaction(&[SYLEX, MERFOLK])
        .battlefield(P1, &[SYLEX])
        .hand(P0, &[PORTAL, MERFOLK])
        .actions(&[
            ME.plays(PORTAL),
            ME.chooses_named("Island"),
            ME.casts(MERFOLK),
            ME.life(19),
        ]),
    // Ruling: "If Thran Portal somehow gains another mana ability, that ability also costs an
    // additional 1 life to activate."
    Scenario::new("an ability that Chromatic Lantern gives Thran Portal costs 1 life")
        .interaction(&[LANTERN, MERFOLK])
        .permanents(P0, &[vellum_scenario::Permanent::new(LANTERN).tapped()])
        .hand(P0, &[PORTAL, MERFOLK])
        .actions(&[
            ME.plays(PORTAL),
            ME.chooses_named("Swamp"),
            ME.casts(MERFOLK),
            ME.life(19),
            ME.tapped(PORTAL, 1),
        ]),
    // Ruling: "If a Thran Portal somehow enters the battlefield without a basic land type having
    // been chosen for it, it does not have any mana abilities."
    Scenario::new("Thran Portal without a chosen type makes no mana")
        .interaction(&[MERFOLK])
        .battlefield(P0, &[PORTAL])
        .hand(P0, &[MERFOLK, ISLAND])
        .actions(&[can_cast(MERFOLK, false)]),
    // Ruling: "If you control more than one Thran Portal, the last ability of each of them applies
    // only to itself."
    Scenario::new("another Thran Portal adds no life to the first's mana")
        .interaction(&[MERFOLK])
        .battlefield(P0, &[PORTAL])
        .hand(P0, &[PORTAL, MERFOLK])
        .actions(&[
            ME.plays(PORTAL),
            ME.chooses_named("Island"),
            ME.casts(MERFOLK),
            ME.life(19),
        ]),
    // The life of each activation must be there for it (see CR 119.4).
    Scenario::new("a player with 1 life can't pay for two Thran Portals' mana")
        .interaction(&[RANGER, WARRIOR])
        .life(P0, 1)
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .hand(P0, &[PORTAL, PORTAL, RANGER, WARRIOR])
        .actions(&[
            ME.plays(PORTAL),
            ME.chooses_named("Forest"),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(PORTAL),
            ME.chooses_named("Forest"),
            can_cast(RANGER, true),
            can_cast(WARRIOR, false),
        ]),
    Scenario::new("a player with 3 life pays 2 for two Thran Portals' mana")
        .interaction(&[WARRIOR])
        .life(P0, 3)
        .library(P0, &[FOREST, FOREST, FOREST])
        .library(P1, &[FOREST, FOREST, FOREST])
        .hand(P0, &[PORTAL, PORTAL, WARRIOR])
        .actions(&[
            ME.plays(PORTAL),
            ME.chooses_named("Forest"),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(PORTAL),
            ME.chooses_named("Forest"),
            ME.casts(WARRIOR),
            ME.life(1),
            ME.tapped(PORTAL, 2),
        ]),
    Scenario::new("an Island pays before Thran Portal does")
        .interaction(&[MERFOLK])
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[PORTAL, MERFOLK])
        .actions(&[
            ME.plays(PORTAL),
            ME.chooses_named("Island"),
            ME.casts(MERFOLK),
            ME.life(20),
            ME.tapped(ISLAND, 1),
        ]),
];

const YASHARN: &str = names::YASHARN_IMPLACABLE_EARTH;
const HEATH: &str = names::FETID_HEATH;
const RITES: &str = names::VILLAGE_RITES;
const ARBOR: &str = names::DRYAD_ARBOR;
const ELDER: &str = names::SAKURA_TRIBE_ELDER;
const ALTAR: &str = names::PHYREXIAN_ALTAR;
const BLOOD: &str = names::INNOCENT_BLOOD;
const SQUELCHER: &str = names::HEXING_SQUELCHER;
const BOUNCE: &str = names::UNSUMMON;

/// A cost to cast or activate includes a mana ability's cost. Ward and instructions to
/// sacrifice during resolution are outside the prohibition.
const RESTRICTED: &[Scenario] = &[
    Scenario::new("Yasharn stops an opponent from paying life for Mana Confluence")
        .interaction(&[CONFLUENCE, MERFOLK])
        .battlefield(P1, &[YASHARN])
        .battlefield(P0, &[CONFLUENCE])
        .hand(P0, &[MERFOLK, ISLAND])
        .actions(&[can_cast(MERFOLK, false)]),
    Scenario::new("Yasharn stops the life Thran Portal adds to its Island ability")
        .interaction(&[PORTAL, MERFOLK, RANGER])
        .battlefield(P0, &[YASHARN, FOREST])
        .hand(P0, &[PORTAL, MERFOLK, RANGER])
        .actions(&[
            ME.plays(PORTAL),
            ME.chooses_named("Island"),
            can_cast(MERFOLK, false),
        ]),
    Scenario::new("Yasharn prevents sacrificing a Treasure for mana")
        .interaction(&[names::HULLBREACHER, MERFOLK])
        .battlefield(P1, &[YASHARN])
        .permanents(P0, &[Permanent::token(TREASURE_TOKEN)])
        .hand(P0, &[MERFOLK, ISLAND])
        .hand(P1, &[names::HULLBREACHER])
        .actions(&[can_cast(MERFOLK, false), ME.controls(TREASURE_TOKEN, 1)]),
    Scenario::new("Yasharn leaves Phyrexian Altar without a creature it can sacrifice")
        .interaction(&[ALTAR, MERFOLK])
        .battlefield(P0, &[YASHARN, ALTAR, BEARS])
        .hand(P0, &[MERFOLK, ISLAND])
        .actions(&[can_cast(MERFOLK, false)]),
    Scenario::new("Yasharn stops Greed and Sakura-Tribe Elder")
        .interaction(&[GREED, ELDER])
        .battlefield(P0, &[GREED, ELDER, SWAMP])
        .battlefield(P1, &[YASHARN])
        .hand(P0, &[ISLAND])
        .actions(&[ME.can_activate(GREED, false), ME.can_activate(ELDER, false)]),
    Scenario::new("Yasharn stops Polluted Delta, whose cost takes 1 life")
        .interaction(&[names::POLLUTED_DELTA])
        .battlefield(P0, &[YASHARN, names::POLLUTED_DELTA])
        .library(P0, &[ISLAND])
        .hand(P0, &[ISLAND])
        .actions(&[ME.can_activate(names::POLLUTED_DELTA, false)]),
    Scenario::new("Yasharn lets Crystal Vein be sacrificed for mana")
        .interaction(&[names::CRYSTAL_VEIN, names::MIND_STONE])
        .battlefield(P0, &[YASHARN, names::CRYSTAL_VEIN])
        .hand(P0, &[names::MIND_STONE])
        .actions(&[
            ME.casts(names::MIND_STONE),
            ME.has(Zone::Graveyard, names::CRYSTAL_VEIN, 1),
        ]),
    // K'rrik would let 2 life pay the {W/B}, so without Yasharn the activation asks how to pay.
    Scenario::new("Yasharn leaves the price of Fetid Heath's mana ability to a Swamp under K'rrik")
        .interaction(&[KRRIK, HEATH])
        .battlefield(P1, &[YASHARN])
        .battlefield(P0, &[KRRIK, HEATH, SWAMP])
        .actions(&[
            ME.activates(HEATH, 1),
            ME.tapped(SWAMP, 1),
            ME.life(20),
            ME.chooses_color(Colors::BLACK),
            ME.chooses_color(Colors::BLACK),
            ME.mana(ManaColor::Black, 2),
        ]),
    Scenario::new("Yasharn keeps Dismember from being cast for life")
        .interaction(&[DISMEMBER])
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[YASHARN])
        .hand(P0, &[DISMEMBER, ISLAND])
        .actions(&[can_cast(DISMEMBER, false)]),
    Scenario::new("Yasharn lets mana pay both Phyrexian symbols of Dismember")
        .interaction(&[DISMEMBER])
        .battlefield(P0, &[SWAMP; 3])
        .battlefield(P1, &[YASHARN])
        .hand(P0, &[DISMEMBER])
        .actions(&[ME.casts(DISMEMBER), ME.life(20), ME.tapped(SWAMP, 3)]),
    Scenario::new("Yasharn stops Force of Will's alternative cost on the opponent's turn")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[FORCE, MERFOLK])
        .battlefield(P0, &[YASHARN])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P0, &[FORCE, MERFOLK])
        .hand(P1, &[BEARS])
        .actions(&[THEM.casts(BEARS), can_cast(FORCE, false)]),
    Scenario::new("Yasharn allows Toxic Deluge for zero life")
        .interaction(&[names::TOXIC_DELUGE])
        .battlefield(P0, &[SWAMP; 3])
        .battlefield(P1, &[YASHARN])
        .hand(P0, &[names::TOXIC_DELUGE])
        .actions(&[
            ME.casts(names::TOXIC_DELUGE),
            ME.life(20),
            Resolve,
            THEM.pt(YASHARN, 4, 4),
        ]),
    Scenario::new("Yasharn cannot pay the additional cost of Village Rites")
        .interaction(&[RITES])
        .battlefield(P0, &[YASHARN, SWAMP])
        .hand(P0, &[RITES, ISLAND])
        .actions(&[can_cast(RITES, false)]),
    Scenario::new("Yasharn leaves Nahiri's Sacrifice no creature to give it an X")
        .interaction(&[names::NAHIRIS_SACRIFICE])
        .battlefield(P0, &[YASHARN, BEARS, names::MOUNTAIN, names::MOUNTAIN])
        .battlefield(P1, &[MERFOLK])
        .hand(P0, &[names::NAHIRIS_SACRIFICE, ISLAND])
        .actions(&[can_cast(names::NAHIRIS_SACRIFICE, false)]),
    Scenario::new("With Yasharn only Dryad Arbor can pay for Village Rites")
        .interaction(&[RITES, ARBOR])
        .battlefield(P0, &[YASHARN, ARBOR, SWAMP])
        .hand(P0, &[RITES])
        .library(P0, &[FOREST; 3])
        .actions(&[
            ME.casts(RITES),
            ME.has(Zone::Graveyard, ARBOR, 1),
            ME.controls(YASHARN, 1),
            Resolve,
            ME.has(Zone::Hand, FOREST, 2),
        ]),
    Scenario::new("Yasharn can be sacrificed as Innocent Blood resolves")
        .interaction(&[BLOOD])
        .battlefield(P0, &[YASHARN, SWAMP])
        .hand(P0, &[BLOOD])
        .actions(&[
            ME.casts(BLOOD),
            Resolve,
            ME.has(Zone::Graveyard, YASHARN, 1),
        ]),
    Scenario::new("Yasharn allows life to be paid as ward resolves")
        .interaction(&[SQUELCHER, BOUNCE])
        .battlefield(P1, &[YASHARN, SQUELCHER])
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[BOUNCE])
        .actions(&[
            ME.casts(BOUNCE),
            ME.targets(YASHARN),
            Resolve,
            ME.yes(),
            ME.life(18),
            Resolve,
            THEM.has(Zone::Hand, YASHARN, 1),
        ]),
    Scenario::new("Yasharn finds a basic Forest and a basic Plains")
        .battlefield(P0, &[FOREST, FOREST, PLAINS, PLAINS])
        .hand(P0, &[YASHARN])
        .library(P0, &[FOREST, FOREST, PLAINS])
        .actions(&[
            ME.casts(YASHARN),
            Resolve,
            Resolve,
            ME.picks_up_to(FOREST),
            ME.picks_up_to(PLAINS),
            ME.has(Zone::Hand, FOREST, 1),
            ME.has(Zone::Hand, PLAINS, 1),
        ]),
    Scenario::new("Yasharn can stop after finding a basic Plains")
        .battlefield(P0, &[FOREST, FOREST, PLAINS, PLAINS])
        .hand(P0, &[YASHARN])
        .library(P0, &[FOREST, PLAINS])
        .actions(&[
            ME.casts(YASHARN),
            Resolve,
            Resolve,
            ME.picks_up_to(PLAINS),
            ME.done_picking(),
            ME.has(Zone::Hand, FOREST, 0),
            ME.has(Zone::Hand, PLAINS, 1),
        ]),
];

/// This module's scenarios by the card that has the rule, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DREAMS, ONE),
    (DREAMS, SEVERAL),
    (FLESH, BLACK),
    (FAITH, TWO_COLORS),
    (SYLEX, BARRED),
    (SYLEX, NOT_BARRED),
    (PORTAL, PORTALS),
    (YASHARN, RESTRICTED),
];
