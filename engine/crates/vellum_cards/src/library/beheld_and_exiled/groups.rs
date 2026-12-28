//! Beholding several objects as one cost (see [CR 701.4a]): two creatures of a creature type the
//! caster names first, which the spell reads as it resolves (see [CR 607.2d]), and three Elementals for
//! a flashback cost.
//!
//! [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
//! [CR 701.4a]: https://yawgatog.com/resources/magic-rules/#R7014a

use vellum_engine::TurnStep;
use vellum_engine::Zone;
use vellum_engine::card::{Castings, FaceIx};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, advance_to};

use crate::names;

/// {X}{G}: search for a creature card with mana value X or less, after beholding two creatures of a
/// type if its caster likes.
pub(super) const REUNION: &str = names::CELESTIAL_REUNION;
/// {3}{R}: copy target creature you control. Flashback—{1}{R}, Behold three Elementals.
pub(super) const KINDLE: &str = names::KINDLE_THE_INNER_FLAME;
/// {G}{G}, an Elf.
const WARRIOR: &str = names::ELVISH_WARRIOR;
/// {G}, an Elf that taps for {G}.
const LLANOWAR: &str = names::LLANOWAR_ELVES;
/// {1}{G}, a creature with changeling.
const CHANGELING: &str = names::WOODLAND_CHANGELING;
/// {1}{G}, a Bear.
const BEARS: &str = names::GRIZZLY_BEARS;
/// A kindred instant with changeling, which has every creature type and is no creature card.
const INVERSION: &str = names::NAMELESS_INVERSION;
const FIRE: &str = names::FIRE_ELEMENTAL;
const EARTH: &str = names::EARTH_ELEMENTAL;
/// A kindred enchantment, an Elemental that is no creature.
const REBELLION: &str = names::REBELLION_OF_THE_FLAMEKIN;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Player 0 casts `card` with its additional cost, or for its flashback cost.
const fn paying(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// Player 0's main phase with {2}{G} for Celestial Reunion, one Elf in play and one in hand.
const ELVES: Scenario = Scenario::setup()
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[FOREST, FOREST, FOREST])
    .permanents(P0, &[Permanent::new(LLANOWAR).tapped()])
    .hand(P0, &[REUNION, WARRIOR]);

pub(super) const REUNITES: &[Scenario] = &[
    ELVES
        .titled("Two Elves beheld in hand and in play put the Elf found onto the battlefield")
        .interaction(&[WARRIOR, LLANOWAR])
        .library(P0, &[WARRIOR, MOUNTAIN, MOUNTAIN])
        .actions(&[
            paying(REUNION),
            ME.x(2),
            ME.picks(LLANOWAR),
            ME.has(Zone::Hand, WARRIOR, 1),
            Resolve,
            ME.picks_up_to(WARRIOR),
            ME.controls(WARRIOR, 1),
            ME.controls(LLANOWAR, 1),
            ME.has(Zone::Hand, WARRIOR, 1),
        ]),
    ELVES
        .titled("Celestial Reunion puts a found creature of another type into the hand")
        .interaction(&[WARRIOR, LLANOWAR])
        .library(P0, &[BEARS, MOUNTAIN, MOUNTAIN])
        .actions(&[
            paying(REUNION),
            ME.x(2),
            ME.picks(LLANOWAR),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.controls(BEARS, 0),
            ME.has(Zone::Hand, BEARS, 1),
        ]),
    ELVES
        .titled("Celestial Reunion puts the card found into the hand when nothing was beheld")
        .interaction(&[WARRIOR, LLANOWAR])
        .library(P0, &[WARRIOR, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(REUNION),
            ME.x(2),
            Resolve,
            ME.picks_up_to(WARRIOR),
            ME.controls(WARRIOR, 0),
            ME.has(Zone::Hand, WARRIOR, 2),
        ]),
    ELVES
        .titled("Celestial Reunion may find nothing and still shuffles")
        .interaction(&[WARRIOR, LLANOWAR])
        .library(P0, &[WARRIOR, MOUNTAIN, MOUNTAIN])
        .actions(&[
            paying(REUNION),
            ME.x(2),
            ME.picks(LLANOWAR),
            Resolve,
            ME.done_picking(),
            ME.controls(WARRIOR, 0),
            ME.has(Zone::Hand, WARRIOR, 1),
            ME.has_cards(Zone::Library, 3),
        ]),
    ELVES
        .titled("A creature with changeling is beheld as a Bear, and one found is a Bear too")
        .interaction(&[LLANOWAR, CHANGELING])
        .permanents(
            P0,
            &[Permanent::new(BEARS), Permanent::new(LLANOWAR).tapped()],
        )
        .hand(P0, &[REUNION, CHANGELING])
        .library(P0, &[CHANGELING, MOUNTAIN, MOUNTAIN])
        .actions(&[
            paying(REUNION),
            ME.x(2),
            ME.chooses_named("Bear"),
            ME.picks(BEARS),
            Resolve,
            ME.picks_up_to(CHANGELING),
            ME.controls(CHANGELING, 1),
            ME.has(Zone::Hand, CHANGELING, 1),
        ]),
    ELVES
        .titled("A kindred card is no creature to behold for Celestial Reunion")
        .interaction(&[WARRIOR, INVERSION, CHANGELING])
        .permanents(P0, &[])
        .hand(P0, &[REUNION, WARRIOR, INVERSION, CHANGELING])
        .library(P0, &[WARRIOR, MOUNTAIN, MOUNTAIN])
        .actions(&[
            paying(REUNION),
            ME.x(2),
            ME.chooses_named("Elf"),
            ME.picks(WARRIOR),
            // The changeling is the only other creature card, so nothing more is asked.
            Resolve,
            ME.picks_up_to(WARRIOR),
            ME.controls(WARRIOR, 1),
        ]),
];

/// Player 0's main phase with {1}{R} for the flashback cost of Kindle the Inner Flame.
const FLASHES_BACK: Scenario = Scenario::setup()
    .at(1, P0, TurnStep::PrecombatMain)
    .library(P0, &[MOUNTAIN; 3])
    .library(P1, &[MOUNTAIN; 3])
    .graveyard(P0, &[KINDLE]);

pub(super) const KINDLES: &[Scenario] = &[
    FLASHES_BACK
        .titled("Three Elementals in hand and in play pay the flashback cost")
        .interaction(&[FIRE, EARTH, REBELLION])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FIRE])
        .hand(P0, &[EARTH, REBELLION])
        .actions(&[
            paying(KINDLE),
            ME.picks(FIRE),
            ME.picks(EARTH),
            ME.has(Zone::Hand, EARTH, 1),
            ME.has(Zone::Hand, REBELLION, 1),
            Resolve,
            ME.controls(FIRE, 2),
            ME.has(Zone::Exile, KINDLE, 1),
        ]),
    FLASHES_BACK
        .titled("The player picks which three of four Elementals to behold")
        .interaction(&[FIRE, EARTH, REBELLION, CHANGELING])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FIRE, REBELLION])
        .hand(P0, &[EARTH, CHANGELING])
        .actions(&[
            paying(KINDLE),
            ME.picks(FIRE),
            ME.picks(EARTH),
            ME.picks(CHANGELING),
            Resolve,
            ME.controls(FIRE, 2),
            ME.has(Zone::Hand, EARTH, 1),
            ME.has(Zone::Hand, CHANGELING, 1),
        ]),
    FLASHES_BACK
        .titled("The copy made for a flashback cost is sacrificed at the end step")
        .interaction(&[FIRE, EARTH, CHANGELING])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FIRE, EARTH])
        .hand(P0, &[CHANGELING])
        .actions(&[
            paying(KINDLE),
            ME.targets(FIRE),
            ME.picks(FIRE),
            ME.picks(EARTH),
            Resolve,
            ME.controls(FIRE, 2),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(FIRE, 1),
        ]),
];
