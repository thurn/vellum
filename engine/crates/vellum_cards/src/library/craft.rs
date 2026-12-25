//! Craft with one or more materials or one of each of several kinds, what a permanent exiled as one
//! triggers, and what the permanent it returns as reads of them
//! ([CR 702.167c](https://yawgatog.com/resources/magic-rules/#R702167c)): "An ability of a
//! permanent may refer to the exiled cards used to craft it. This refers to cards in exile that
//! were exiled to pay the activation cost of the craft ability that put this permanent onto the
//! battlefield."

use vellum_card::{Castings, Colors, CounterKind, FaceIx, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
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
const THRONE: &str = names::THRONE_OF_THE_GRIM_CAPTAIN;
const CAPTAIN: &str = "The Grim Captain";
const GNOME: &str = names::MARKET_GNOME;
const BRICKS: &str = names::CLAY_FIRED_BRICKS;
const KILN: &str = "Cosmium Kiln";
const MERFOLK: &str = names::MERFOLK_ASSASSIN;
/// A Merfolk with "Whenever this creature attacks or blocks, untap target permanent."
const SKYSCOUT: &str = names::MERFOLK_SKYSCOUT;
const PIRATE: &str = names::MARAUDING_MAKO;
const VAMPIRE: &str = names::VISCERA_SEER;
/// Every creature type.
const CHANGELING: &str = names::WEBWEAVER_CHANGELING;
const PAINTER: &str = names::PAINTERS_SERVANT;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;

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

/// "Craft with a Dinosaur, a Merfolk, a Pirate, and a Vampire {4}."
pub const ONE_OF_EACH: &[Scenario] = &[
    // "If the materials required include multiple objects, you may exile some of them from among
    // permanents you control and the rest from among cards in your graveyard."
    Scenario::new("The Throne crafts with a creature of each of four types from both zones")
        .interaction(&[BRONTODON, MERFOLK, PIRATE, VAMPIRE, ELVES])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                THRONE, BRONTODON, MERFOLK, BEARS, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .graveyard(P0, &[PIRATE, VAMPIRE, ELVES])
        .actions(&[
            ME.activates(THRONE, 1),
            ME.picks(BRONTODON),
            ME.picks(MERFOLK),
            ME.picks(PIRATE),
            stack(1),
            ME.has(Zone::Exile, THRONE, 1),
            ME.has(Zone::Exile, BRONTODON, 1),
            ME.has(Zone::Exile, MERFOLK, 1),
            ME.has(Zone::Exile, PIRATE, 1),
            ME.has(Zone::Exile, VAMPIRE, 1),
            ME.has(Zone::Graveyard, ELVES, 1),
            Resolve,
            ME.pt(CAPTAIN, 7, 7),
            ME.controls(BEARS, 1),
        ]),
    // "The Dinosaur, Merfolk, Pirate, and Vampire exiled to pay Throne of the Grim Captain's craft
    // cost need to be separate objects. One creature with changeling is not enough."
    Scenario::new("A changeling stands for only one of the Throne's four materials")
        .interaction(&[CHANGELING, MERFOLK, VAMPIRE, PIRATE])
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(THRONE).tapped(),
                Permanent::new(CHANGELING),
                Permanent::new(MERFOLK).tapped(),
                Permanent::new(MOUNTAIN),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .graveyard(P0, &[VAMPIRE])
        .hand(P0, &[PIRATE])
        .actions(&[
            ME.can_activate(THRONE, false),
            ME.casts(PIRATE),
            Resolve,
            ME.can_activate(THRONE, true),
            ME.activates(THRONE, 1),
            ME.picks(CHANGELING),
            ME.picks(MERFOLK),
            ME.picks(PIRATE),
            Resolve,
            ME.controls(CAPTAIN, 1),
            ME.has(Zone::Exile, CHANGELING, 1),
            ME.has(Zone::Exile, VAMPIRE, 1),
        ]),
    // "Partial payments are not allowed" (see CR 601.2h): with one Dinosaur picked, the other would
    // leave the Merfolk, the Pirate or the Vampire out, so only those three are offered.
    Scenario::new("The Throne takes one of two Dinosaurs and leaves the other")
        .interaction(&[BRONTODON, KETRADON, MERFOLK, PIRATE, VAMPIRE])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[THRONE, BRONTODON, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[KETRADON, MERFOLK, PIRATE, VAMPIRE])
        .actions(&[
            ME.activates(THRONE, 1),
            ME.deciding(DecisionKind::ChooseObject, 5),
            ME.picks(KETRADON),
            ME.deciding(DecisionKind::ChooseObject, 3),
            ME.picks(MERFOLK),
            ME.picks(PIRATE),
            Resolve,
            ME.controls(CAPTAIN, 1),
            ME.controls(BRONTODON, 1),
            ME.has(Zone::Exile, KETRADON, 1),
        ]),
];

/// "Whenever The Grim Captain attacks, each opponent sacrifices a nonland permanent of their
/// choice. Then you may put an exiled creature card used to craft The Grim Captain onto the
/// battlefield under your control tapped and attacking."
pub const RETURNS_ATTACKING: &[Scenario] = &[
    // "Although the creature card you put onto the battlefield is an attacking creature, it was
    // never declared as an attacking creature": the Skyscout's ability does not trigger.
    Scenario::new("The Grim Captain returns a creature that crafted it, attacking")
        .interaction(&[SKYSCOUT, BRONTODON])
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[Permanent::new(THRONE)
                .transformed()
                .exiled_with(&[SKYSCOUT, BRONTODON])],
        )
        .battlefield(P1, &[BEARS, ARTIFACT, FOREST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CAPTAIN),
            Resolve,
            THEM.picks(BEARS),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(ARTIFACT, 1),
            THEM.controls(FOREST, 1),
            ME.yes(),
            ME.picks(SKYSCOUT),
            stack(0),
            ME.attacking(SKYSCOUT, 1),
            ME.tapped(SKYSCOUT, 1),
            ME.has(Zone::Exile, BRONTODON, 1),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(11),
            ME.life(27),
        ]),
    Scenario::new("The Throne crafts The Grim Captain, which attacks with one of its materials")
        .interaction(&[BRONTODON, MERFOLK, PIRATE, VAMPIRE])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[THRONE, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[BRONTODON, MERFOLK, PIRATE, VAMPIRE])
        .library(P0, &[SWAMP, SWAMP])
        .battlefield(P1, &[ARTIFACT, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.activates(THRONE, 1),
            ME.picks(BRONTODON),
            ME.picks(MERFOLK),
            ME.picks(PIRATE),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CAPTAIN),
            Resolve,
            ME.yes(),
            ME.picks(BRONTODON),
            THEM.has(Zone::Graveyard, ARTIFACT, 1),
            THEM.controls(FOREST, 1),
            ME.attacking(BRONTODON, 1),
            ME.tapped(BRONTODON, 1),
            ME.has(Zone::Exile, MERFOLK, 1),
            advance_to(3, TurnStep::CombatDamage),
            THEM.life(10),
            ME.life(27),
        ]),
    Scenario::new("The Grim Captain's controller may leave the creature in exile")
        .interaction(&[BRONTODON])
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[Permanent::new(THRONE)
                .transformed()
                .exiled_with(&[BRONTODON])],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CAPTAIN),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.no(),
            ME.has(Zone::Exile, BRONTODON, 1),
            ME.controls(BRONTODON, 0),
        ]),
];

/// "When this creature is exiled from the battlefield while you're activating a craft ability, you
/// gain 1 life and draw a card."
pub const EXILED_TO_CRAFT: &[Scenario] = &[
    // "Market Gnome's last ability will go onto the stack above the craft ability that caused it to
    // trigger."
    Scenario::new("Market Gnome exiled to craft triggers above the craft ability")
        .interaction(&[BRICKS])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                BRICKS, GNOME, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(BRICKS, 1),
            stack(2),
            Resolve,
            ME.life(21),
            ME.has(Zone::Hand, ISLAND, 1),
            ME.controls(KILN, 0),
            Resolve,
            ME.controls(KILN, 1),
            ME.has(Zone::Exile, GNOME, 1),
        ]),
    Scenario::new("Two Market Gnomes exiled to craft trigger once each")
        .interaction(&[STANDARD])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                STANDARD, GNOME, GNOME, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(STANDARD, 1),
            ME.picks(GNOME),
            ME.picks_up_to(GNOME),
            ME.done_picking(),
            stack(3),
            Resolve,
            Resolve,
            ME.life(22),
            ME.has(Zone::Hand, ISLAND, 2),
        ]),
    Scenario::new("Market Gnome exiled from a graveyard to craft does not trigger")
        .interaction(&[BRICKS])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                BRICKS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .graveyard(P0, &[GNOME])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(BRICKS, 1),
            stack(1),
            ME.has(Zone::Exile, GNOME, 1),
            Resolve,
            ME.life(20),
            ME.controls(KILN, 1),
        ]),
    // The craft ability is on the stack, so its player is no longer activating it.
    Scenario::new("Market Gnome exiled in response to a craft ability does not trigger")
        .interaction(&[BRICKS, names::SWORDS_TO_PLOWSHARES])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                BRICKS, GNOME, BEARS, ARTIFACT, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                PLAINS,
            ],
        )
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[names::SWORDS_TO_PLOWSHARES])
        .actions(&[
            ME.activates(BRICKS, 1),
            ME.picks(ARTIFACT),
            stack(1),
            THEM.casts(names::SWORDS_TO_PLOWSHARES),
            THEM.targets(GNOME),
            Resolve,
            ME.has(Zone::Exile, GNOME, 1),
            stack(1),
            ME.life(20),
        ]),
    // The merged permanent is Gemrazer with the abilities of the card under it (see CR 702.140e).
    Scenario::new("Market Gnome under a mutated creature exiled to craft triggers")
        .interaction(&[names::GEMRAZER, names::TITHING_BLADE])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::TITHING_BLADE,
                GNOME,
                FOREST,
                FOREST,
                FOREST,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
            ],
        )
        .hand(P0, &[names::GEMRAZER])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::GEMRAZER,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.yes(),
            ME.controls(names::GEMRAZER, 1),
            ME.controls(GNOME, 0),
            ME.activates(names::TITHING_BLADE, 1),
            stack(2),
            Resolve,
            ME.life(21),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (LATTICE, ONE_OR_MORE),
    (STANDARD, EXILED_COLORS),
    (JEWEL, LENT_ONCE_EACH_TURN),
    (THRONE, ONE_OF_EACH),
    (THRONE, RETURNS_ATTACKING),
    (GNOME, EXILED_TO_CRAFT),
];
