//! Craft with one or more materials, and what the permanent it returns as reads of them
//! ([CR 702.167c](https://yawgatog.com/resources/magic-rules/#R702167c)): "An ability of a
//! permanent may refer to the exiled cards used to craft it. This refers to cards in exile that
//! were exiled to pay the activation cost of the craft ability that put this permanent onto the
//! battlefield."

use vellum_card::{Colors, ManaColor};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, stack};

use crate::{names, props};

const LATTICE: &str = names::SAHEELIS_LATTICE;
const RAPTOR: &str = "Mastercraft Raptor";
const STANDARD: &str = names::SUNBIRD_STANDARD;
const EFFIGY: &str = "Sunbird Effigy";
const PAINTER: &str = names::PAINTERS_SERVANT;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;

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

/// "Craft with one or more Dinosaurs", and "Mastercraft Raptor's power is equal to the total
/// power of the exiled cards used to craft it."
pub const ONE_OR_MORE: &[Scenario] = &[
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

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(LATTICE, ONE_OR_MORE), (STANDARD, EXILED_COLORS)];
