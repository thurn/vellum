//! Craft with one or more materials, and what the permanent it returns as reads of them
//! ([CR 702.167c](https://yawgatog.com/resources/magic-rules/#R702167c)): "An ability of a
//! permanent may refer to the exiled cards used to craft it. This refers to cards in exile that
//! were exiled to pay the activation cost of the craft ability that put this permanent onto the
//! battlefield."

use vellum_card::{Colors, CounterKind, ManaColor};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const LATTICE: &str = names::SAHEELIS_LATTICE;
const RAPTOR: &str = "Mastercraft Raptor";
const STANDARD: &str = names::SUNBIRD_STANDARD;
const EFFIGY: &str = "Sunbird Effigy";
const JEWEL: &str = names::THE_ENIGMA_JEWEL;
const LOCUS: &str = "Locus of Enlightenment";
/// "{T}: This creature deals 1 damage to any target."
const PINGER: &str = names::PRODIGAL_SORCERER;
/// "{B}: This creature deals 1 damage to each creature and each player."
const WUMPUS: &str = names::THRASHING_WUMPUS;
/// "{T}: Add {G}."
const ELVES: &str = names::LLANOWAR_ELVES;
const PAINTER: &str = names::PAINTERS_SERVANT;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;

/// A Dinosaur that is 3/4.
const BRONTODON: &str = names::THRASHING_BRONTODON;
/// A Dinosaur that is 6/6.
const KETRADON: &str = names::MIGRATING_KETRADON;
/// A green and white Dinosaur that is 2/3.
const HUATLIS: &str = names::HUATLIS_RAPTOR;
const BEARS: &str = props::GREEN_CREATURE.card;
/// A red Dinosaur.
const PYROCERATOPS: &str = names::PYROCERATOPS;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A colorless artifact.
const ARTIFACT: &str = props::EQUIPMENT.card;
/// Something to cast, so that the player keeps priority and the mana.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const TOKEN: &str = "Dinosaur Token";
/// A 3/3 Dinosaur that creates another as it enters.
const MAKER: &str = names::CRESTED_HERDCALLER;
/// "{T}: Exile target card from a graveyard", which it lends nothing of itself.
const CAULDRON: &str = names::AGATHAS_SOUL_CAULDRON;
/// "{1}: Exile target card from a graveyard."
const CURATOR: &str = names::KEEN_EYED_CURATOR;
/// "{T}: Exile target card from a graveyard", and "{6}, {T}, Sacrifice: Put each creature card
/// exiled with this artifact onto the battlefield under your control".
const VACUUM: &str = names::GHOST_VACUUM;

/// "Craft with one or more Dinosaurs", and "Mastercraft Raptor's power is equal to the total
/// power of the exiled cards used to craft it."
pub const ONE_OR_MORE: &[Scenario] = &[
    // The Cauldron gives the Raptor the Curator's "exile target card", and the Ketradon it
    // exiles that way was not used to craft it (see CR 702.167c).
    Scenario::new("Mastercraft Raptor adds no power for a card it exiled after it was crafted")
        .interaction(&[CAULDRON, CURATOR, BRONTODON, KETRADON])
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(CAULDRON).tapped().exiled_with(&[CURATOR]),
                Permanent::new(LATTICE)
                    .transformed()
                    .counters(CounterKind::PlusOne, 1)
                    .exiled_with(&[BRONTODON]),
                Permanent::new(FOREST),
            ],
        )
        .graveyard(P1, &[KETRADON])
        .actions(&[
            ME.pt(RAPTOR, 4, 5),
            ME.activates_lent(RAPTOR, 0, 0),
            Resolve,
            THEM.has(Zone::Exile, KETRADON, 1),
            ME.pt(RAPTOR, 4, 5),
        ]),
    Scenario::new("Saheeli's Lattice crafts with a Dinosaur from each zone and adds their power")
        .interaction(&[BRONTODON, KETRADON, HUATLIS])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                LATTICE, BRONTODON, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .graveyard(P0, &[KETRADON, HUATLIS])
        .actions(&[
            ME.activates(LATTICE, 1),
            ME.picks(BRONTODON),
            ME.picks_up_to(KETRADON),
            ME.done_picking(),
            stack(1),
            ME.has_cards(Zone::Exile, 3),
            Resolve,
            ME.pt(RAPTOR, 9, 4),
            ME.controls(BEARS, 1),
            ME.has(Zone::Exile, BRONTODON, 1),
            ME.has(Zone::Exile, KETRADON, 1),
            ME.has(Zone::Graveyard, HUATLIS, 1),
        ]),
    Scenario::new("Saheeli's Lattice crafts with one Dinosaur and leaves the other")
        .interaction(&[BRONTODON, KETRADON])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                LATTICE, BRONTODON, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .graveyard(P0, &[KETRADON])
        .actions(&[
            ME.activates(LATTICE, 1),
            ME.picks(KETRADON),
            ME.done_picking(),
            Resolve,
            ME.pt(RAPTOR, 6, 4),
            ME.controls(BRONTODON, 1),
        ]),
    Scenario::new("A Dinosaur token crafts Mastercraft Raptor and leaves no card to count")
        .interaction(&[BRONTODON, MAKER])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                LATTICE, FOREST, FOREST, FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[MAKER])
        .graveyard(P0, &[BRONTODON])
        .actions(&[
            ME.casts(MAKER),
            Resolve,
            Resolve,
            ME.controls(TOKEN, 1),
            ME.activates(LATTICE, 1),
            ME.picks(TOKEN),
            ME.picks_up_to(BRONTODON),
            ME.done_picking(),
            Resolve,
            ME.controls(TOKEN, 0),
            ME.pt(RAPTOR, 3, 4),
        ]),
];

/// "Sunbird Effigy's power and toughness are each equal to the number of colors among the
/// exiled cards used to craft it", and its mana ability, one mana of each of those colors.
pub const EXILED_COLORS: &[Scenario] = &[
    Scenario::new("Sunbird Effigy counts each color once and adds one mana of each")
        .interaction(&[HUATLIS, PYROCERATOPS])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                STANDARD, BEARS, ARTIFACT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .graveyard(P0, &[HUATLIS, PYROCERATOPS])
        .hand(P0, &[MOUNTAIN, THOPTER])
        .actions(&[
            ME.activates(STANDARD, 1),
            ME.picks(BEARS),
            ME.picks_up_to(ARTIFACT),
            ME.picks_up_to(HUATLIS),
            ME.picks_up_to(PYROCERATOPS),
            ME.done_picking(),
            Resolve,
            ME.pt(EFFIGY, 3, 3),
            // A scenario taps no mana ability right after `Resolve`: the decision it stops at was
            // asked without them.
            ME.plays(MOUNTAIN),
            ME.activates(EFFIGY, 1),
            stack(0),
            ME.tapped(EFFIGY, 1),
            ME.mana(ManaColor::White, 1),
            ME.mana(ManaColor::Red, 1),
            ME.mana(ManaColor::Green, 1),
            ME.mana(ManaColor::Blue, 0),
            ME.mana(ManaColor::Black, 0),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("Sunbird Effigy crafted with only a colorless card dies at once")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                STANDARD, ARTIFACT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .actions(&[
            ME.activates(STANDARD, 1),
            ME.picks(ARTIFACT),
            ME.done_picking(),
            Resolve,
            ME.controls(EFFIGY, 0),
            ME.has(Zone::Graveyard, STANDARD, 1),
            ME.has(Zone::Exile, ARTIFACT, 1),
        ]),
    // "One or more other permanents you control and/or cards from your graveyard": any card.
    Scenario::new("Sunbird Standard crafts with an instant card")
        .interaction(&[BOLT])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[STANDARD, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .graveyard(P0, &[BOLT])
        .actions(&[
            ME.activates(STANDARD, 1),
            ME.picks(BOLT),
            ME.done_picking(),
            Resolve,
            ME.pt(EFFIGY, 1, 1),
            ME.has(Zone::Exile, BOLT, 1),
        ]),
    // "All cards that aren't on the battlefield, spells, and permanents are the chosen color in
    // addition to their other colors": the artifact is red in exile.
    Scenario::new("Painter's Servant gives Sunbird Effigy's colorless material a color")
        .interaction(&[PAINTER])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                STANDARD, ARTIFACT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[PAINTER, MOUNTAIN, THOPTER])
        .actions(&[
            ME.casts(PAINTER),
            Resolve,
            ME.chooses_color(Colors::BLUE),
            ME.activates(STANDARD, 1),
            ME.picks(ARTIFACT),
            ME.done_picking(),
            Resolve,
            ME.pt(EFFIGY, 1, 1),
            // A scenario taps no mana ability right after `Resolve`: the decision it stops at was
            // asked without them.
            ME.plays(MOUNTAIN),
            ME.activates(EFFIGY, 1),
            ME.mana(ManaColor::Blue, 1),
            ME.mana(ManaColor::Red, 0),
        ]),
];

/// "Craft with four or more nonlands with activated abilities", "Locus of Enlightenment has each
/// activated ability of the exiled cards used to craft it. You may activate each of those abilities
/// only once each turn" and "Whenever you activate an ability that isn't a mana ability, copy it.
/// You may choose new targets for the copy."
pub const LENT_ONCE_EACH_TURN: &[Scenario] = &[
    // "You can spend mana from The Enigma Jewel's activated ability to activate its own craft
    // ability, for example."
    Scenario::new("The Enigma Jewel pays for its own craft and Locus copies what it activates")
        .interaction(&[PINGER])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                JEWEL, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .battlefield(P1, &[BEARS])
        .graveyard(P0, &[PINGER, PINGER, PINGER, PINGER, ISLAND])
        .actions(&[
            ME.activates(JEWEL, 2),
            ME.tapped(ISLAND, 7),
            Resolve,
            ME.controls(LOCUS, 1),
            ME.has(Zone::Exile, PINGER, 4),
            ME.activates_lent(LOCUS, 0, 0),
            ME.targets_player(THEM),
            // The ability of Locus is above the one it copies.
            stack(2),
            Resolve,
            ME.targets_player(ME),
            // The copy isn't activated, so nothing copies it.
            stack(2),
            Resolve,
            ME.life(19),
            THEM.life(20),
            Resolve,
            THEM.life(19),
            THEM.controls(BEARS, 1),
        ]),
    // Only the materials are "the exiled cards used to craft it" (see CR 702.167c), so the Wumpus
    // that Locus exiles with the Cauldron's ability lends it nothing.
    Scenario::new("Locus gains no ability of a card it exiled after it was crafted")
        .interaction(&[CAULDRON, PINGER, WUMPUS])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                JEWEL, CAULDRON, SWAMP, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .graveyard(P0, &[PINGER, PINGER, PINGER])
        .graveyard(P1, &[WUMPUS])
        .actions(&[
            ME.activates(JEWEL, 2),
            ME.picks(CAULDRON),
            ME.tapped(ISLAND, 7),
            Resolve,
            ME.controls(LOCUS, 1),
            ME.has(Zone::Exile, CAULDRON, 1),
            ME.activates_lent(LOCUS, 0, 0),
            stack(2),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, WUMPUS, 1),
            Resolve,
            ME.can_activate(LOCUS, false),
        ]),
    // The Vacuum's two abilities are linked to each other on Locus too (see CR 607.5), so the
    // second returns the creature that the first exiled, and none of the materials.
    Scenario::new("Locus returns the card it exiled with a borrowed pair of linked abilities")
        .interaction(&[VACUUM, PINGER])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                JEWEL, VACUUM, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .graveyard(P0, &[PINGER, PINGER, PINGER])
        .graveyard(P1, &[BEARS])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.activates(JEWEL, 2),
            ME.picks(VACUUM),
            ME.tapped(ISLAND, 7),
            Resolve,
            ME.activates_lent(LOCUS, 0, 0),
            stack(2),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates_lent(LOCUS, 0, 1),
            // Locus is sacrificed as the cost, so it copies nothing.
            stack(1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Exile, PINGER, 3),
        ]),
    // "If two of the same card were exiled to craft Locus of Enlightenment, it will have two
    // instances of each of that card's activated abilities. Each of those abilities may be
    // activated once each turn."
    Scenario::new("Locus activates the ability of each of two exiled copies once each turn")
        .interaction(&[WUMPUS])
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[Permanent::new(JEWEL)
                .transformed()
                .exiled_with(&[WUMPUS, WUMPUS])],
        )
        .battlefield(P0, &[SWAMP; 3])
        .library(P0, &[SWAMP; 2])
        .library(P1, &[SWAMP; 2])
        .actions(&[
            ME.activates_lent(LOCUS, 0, 0),
            ME.activates_lent(LOCUS, 0, 1),
            ME.can_activate(LOCUS, false),
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            THEM.life(16),
            ME.life(16),
            ME.can_activate(LOCUS, false),
            advance_to(3, TurnStep::PrecombatMain),
            ME.can_activate(LOCUS, true),
        ]),
    // Mana abilities are lent too, use no stack and are never copied. The ability taps Locus, and
    // the limit of the ability is its own.
    Scenario::new("Locus adds mana with a lent ability and copies no mana ability")
        .interaction(&[ELVES])
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[Permanent::new(JEWEL).transformed().exiled_with(&[ELVES])],
        )
        .hand(P0, &[ELVES])
        .actions(&[
            ME.casts(ELVES),
            ME.tapped(LOCUS, 1),
            stack(1),
            Resolve,
            ME.controls(ELVES, 1),
        ]),
    Scenario::new("Locus of Enlightenment copies the ability of another permanent you control")
        .interaction(&[PINGER])
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[Permanent::new(JEWEL).transformed(), Permanent::new(PINGER)],
        )
        .permanents(P1, &[Permanent::new(PINGER)])
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(18),
            // An opponent's ability is not copied.
            ME.passes(),
            THEM.activates(PINGER, 0),
            THEM.targets_player(ME),
            ME.life(19),
        ]),
    // Sol Ring has an activated ability, a mana ability. Darksteel Relic, the
    // Bears and the Swamp are no materials.
    Scenario::new("The Enigma Jewel crafts only with nonlands that have activated abilities")
        .interaction(&[PINGER, names::SOL_RING, names::DARKSTEEL_RELIC, WUMPUS])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                JEWEL,
                names::SOL_RING,
                names::DARKSTEEL_RELIC,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .graveyard(P0, &[PINGER, WUMPUS, WUMPUS, SWAMP, BEARS])
        .actions(&[
            ME.activates(JEWEL, 2),
            ME.picks(names::SOL_RING),
            ME.picks(PINGER),
            ME.has(Zone::Graveyard, SWAMP, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.controls(LOCUS, 1),
            ME.controls(names::DARKSTEEL_RELIC, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (LATTICE, ONE_OR_MORE),
    (STANDARD, EXILED_COLORS),
    (JEWEL, LENT_ONCE_EACH_TURN),
];
