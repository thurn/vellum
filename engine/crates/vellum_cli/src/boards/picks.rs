//! Choices of counters, modes and cards across zones.

use vellum_card_names::names::{
    ACT_OF_TREASON, AUGUR_OF_AUTUMN, COUNTERSPELL, DAMN, DARK_MATTER_MANIPULATOR, DARK_RITUAL,
    DARKSTEEL_COLOSSUS, DAUTHI_VOIDWALKER, DEMONIC_TUTOR, DOOMSDAY, DURESS, FLUX_CHANNELER, FOREST,
    GET_LOST, GRIZZLY_BEARS, GYLWAIN_CASTING_DIRECTOR, HILL_GIANT, INVADE_THE_CITY, ISLAND,
    KABIRA_OUTRIDER, LIBERATED_LIVESTOCK, LLANOWAR_ELVES, MANA_DRAIN, MIND_TWIST, MISHRAS_BAUBLE,
    MOTHER_OF_RUNES, MOUNTAIN, MURDER, NARSET_PARTER_OF_VEILS, NIGHTSHADE_ASSASSIN,
    ONE_WITH_THE_MULTIVERSE, OUST, PACIFISM, PHYREXIAN_DREADNOUGHT, PLAINS, RAISE_THE_ALARM,
    RANCOR, REPRIEVE, SEASON_OF_LOSS, SEASON_OF_THE_BURROW, SNAPCASTER_MAGE, STAR_WHALE, STOCK_UP,
    SWAMP, THOUGHTSEIZE, THUNDERTRAP_TRAINER, WIBBLY_WOBBLY_TIMEY_WIMEY, WILD_GROWTH, YOKED_OX,
};
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, Counters, P0, P1, Permanent, Pick, Scenario};

use super::shorthand::{ISLAND_, LANDS};

const fn revealed_hand(
    name: &'static str,
    spells: &'static [&'static str],
    actions: &'static [Action],
    hand: &'static [&'static str],
) -> Scenario {
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, spells)
        .battlefield(P0, &[SWAMP])
        .hand(P1, hand)
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(actions)
}

/// Boards for choosing counters, modes and cards across zones.
pub(super) const PICKS: &[Scenario] = &[
    // The creature that caused the trigger is on the battlefield while its controller picks.
    Scenario::new("role-for-entrant")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[GYLWAIN_CASTING_DIRECTOR, FOREST, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, GRIZZLY_BEARS), Action::Resolve]),
    // The browser mixes two zones, skips a recipient and leaves the land-only Aura in hand.
    Scenario::new("auras-for-new-tokens")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[MURDER, PACIFISM, WILD_GROWTH])
        .graveyard(P0, &[RANCOR])
        .battlefield(P0, &[LIBERATED_LIVESTOCK, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, MURDER),
            super::shorthand::choose(P0, DecisionKind::Target, LIBERATED_LIVESTOCK),
            Action::Resolve,
            Action::Resolve,
        ]),
    Scenario::new("reveal-from-hand")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[NIGHTSHADE_ASSASSIN, DARK_RITUAL, DURESS, ISLAND])
        .battlefield(P0, &[SWAMP; 4])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, NIGHTSHADE_ASSASSIN),
            Action::Resolve,
            super::shorthand::choose(P0, DecisionKind::Target, GRIZZLY_BEARS),
            Action::Resolve,
        ]),
    // The first spell creates a 2/2 Army. It then counts toward the second spell,
    // which puts three more counters on the same Army.
    Scenario::new("amass-twice")
        .at(6, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[ISLAND, MOUNTAIN, PLAINS, ISLAND, MOUNTAIN, PLAINS])
        .graveyard(P1, &[COUNTERSPELL, OUST])
        .hand(P1, &[INVADE_THE_CITY; 2])
        .hand(P0, &[ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P1, INVADE_THE_CITY),
            Action::Resolve,
            Action::cast(P1, INVADE_THE_CITY),
        ]),
    // Suspend Star Whale and borrow the opponent's Bears before choosing time counters.
    Scenario::new("time-travel-mixed")
        .graveyard(P0, &[RAISE_THE_ALARM])
        .at(7, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                ISLAND_,
                ISLAND_,
                ISLAND_,
                ISLAND_,
                ISLAND_,
                ISLAND_,
                Permanent::new(MOUNTAIN),
                Permanent::token("Soldier Token").counters(CounterKind::Time, 1),
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(GRIZZLY_BEARS).counters(CounterKind::Time, 1)],
        )
        .hand(P0, &[STAR_WHALE, ACT_OF_TREASON, WIBBLY_WOBBLY_TIMEY_WIMEY])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::activate(P0, STAR_WHALE, 1),
            Action::cast(P0, ACT_OF_TREASON),
            Action::choose(P0, DecisionKind::Target, GRIZZLY_BEARS),
            Action::Resolve,
            Action::cast(P0, WIBBLY_WOBBLY_TIMEY_WIMEY),
        ]),
    // One pick includes an avatar, a creature, a planeswalker and a land.
    Scenario::new("proliferate-mixed")
        .at(4, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(FLUX_CHANNELER),
                Permanent::new(GRIZZLY_BEARS).counters(CounterKind::PlusOne, 1),
                Permanent::new(NARSET_PARTER_OF_VEILS).counters(CounterKind::Loyalty, 3),
                ISLAND_.counters(CounterKind::Charge, 1),
            ],
        )
        .player_counters(
            P1,
            &[Counters {
                kind: CounterKind::Poison,
                count: 1,
            }],
        )
        .hand(P0, &[MISHRAS_BAUBLE])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, MISHRAS_BAUBLE)]),
    // No permanent card lies in the graveyard, so the mode that costs three pawprints has no
    // legal target.
    Scenario::new("pawprints-open")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[SEASON_OF_THE_BURROW, ISLAND])
        .library(P0, LANDS)
        .battlefield(P1, &[SNAPCASTER_MAGE, ISLAND, ISLAND])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, SEASON_OF_THE_BURROW)]),
    Scenario::new("pawprints-picked")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[SEASON_OF_THE_BURROW, ISLAND])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .library(P0, LANDS)
        .battlefield(P1, &[SNAPCASTER_MAGE, ISLAND, ISLAND])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, SEASON_OF_THE_BURROW)]),
    // The opponent holds the spell on the stack with one mode chosen five times.
    Scenario::new("pawprints-stack-opponent")
        .at(4, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SNAPCASTER_MAGE, LLANOWAR_ELVES, ISLAND, ISLAND])
        .hand(P0, &[COUNTERSPELL])
        .library(P0, LANDS)
        .battlefield(P1, &[SWAMP; 5])
        .hand(P1, &[SEASON_OF_LOSS])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P1, SEASON_OF_LOSS),
            Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 0 }),
            Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 0 }),
            Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 0 }),
            Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 0 }),
            Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 0 }),
        ]),
    Scenario::new("void-counter-exile")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[DAUTHI_VOIDWALKER, PLAINS, PLAINS])
        .hand(P0, &[PLAINS, GET_LOST])
        .library(P0, LANDS)
        .battlefield(P1, &[SWAMP])
        .hand(P1, &[DARK_MATTER_MANIPULATOR])
        .exile(P1, &[SNAPCASTER_MAGE])
        .library(
            P1,
            &[
                COUNTERSPELL,
                DEMONIC_TUTOR,
                THUNDERTRAP_TRAINER,
                ISLAND,
                PLAINS,
            ],
        )
        .actions(&[
            Action::cast(P1, DARK_MATTER_MANIPULATOR),
            Action::AdvanceTo {
                turn: 3,
                step: TurnStep::PrecombatMain,
            },
        ]),
    // The library is wide enough that the two-zone chooser must scroll its card fan.
    Scenario::new("choice-two-zone-wide")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP; 3])
        .hand(P0, &[DOOMSDAY])
        .graveyard(P0, &[COUNTERSPELL, OUST, PLAINS])
        .library(P0, &[ISLAND; 40])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, DOOMSDAY)]),
    // The Outrider gives itself +3/+3 for a Cleric, a Warrior and a Wizard. Its arrival
    // also gives the Augur three different powers, so Llanowar Elves is castable from the library.
    Scenario::new("party-and-coven")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                MOTHER_OF_RUNES,
                SNAPCASTER_MAGE,
                AUGUR_OF_AUTUMN,
                PLAINS,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .hand(P0, &[KABIRA_OUTRIDER])
        .library(P0, &[LLANOWAR_ELVES, ISLAND, PLAINS])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, KABIRA_OUTRIDER),
            Action::choose(P0, DecisionKind::Target, KABIRA_OUTRIDER),
        ]),
    Scenario::new("choice-library-search")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SNAPCASTER_MAGE, SWAMP, SWAMP])
        .hand(
            P0,
            &[DEMONIC_TUTOR, ISLAND, OUST, STOCK_UP, DAMN, COUNTERSPELL],
        )
        .library(P0, &[ISLAND, COUNTERSPELL, PLAINS, OUST])
        .battlefield(P1, &[THUNDERTRAP_TRAINER, ISLAND, PLAINS])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, DEMONIC_TUTOR)]),
    revealed_hand(
        "revealed-hand",
        &[THOUGHTSEIZE],
        &[
            Action::cast(P0, THOUGHTSEIZE),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        ],
        &[
            ISLAND,
            PLAINS,
            MOUNTAIN,
            OUST,
            REPRIEVE,
            COUNTERSPELL,
            MANA_DRAIN,
        ],
    ),
    revealed_hand(
        "duress-revealed-hand",
        &[DURESS],
        &[
            Action::cast(P0, DURESS),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        ],
        &[FOREST, ISLAND, THUNDERTRAP_TRAINER, OUST, COUNTERSPELL],
    ),
    Scenario::new("choice-x-wide")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[MIND_TWIST])
        .battlefield(P0, &[SWAMP; 11])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, MIND_TWIST)]),
    Scenario::new("random-discard-three")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[MIND_TWIST])
        .battlefield(P0, &[SWAMP; 11])
        .hand(P1, &[ISLAND, PLAINS, OUST, REPRIEVE, COUNTERSPELL])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, MIND_TWIST),
            Action::answer(P0, DecisionKind::X, Pick::Number { n: 3 }),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        ]),
    // The Dreadnought asks for 12 power: itself, or the Colossus with any of the others.
    Scenario::new("sacrifice-by-power")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[PHYREXIAN_DREADNOUGHT, COUNTERSPELL])
        .battlefield(
            P0,
            &[
                DARKSTEEL_COLOSSUS,
                HILL_GIANT,
                GRIZZLY_BEARS,
                YOKED_OX,
                ISLAND,
                ISLAND,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, PHYREXIAN_DREADNOUGHT),
            Action::Resolve,
            Action::Resolve,
        ]),
    // Each of two enchantments lets one spell be cast for nothing, and the cast asks which is used.
    Scenario::new("offer-to-use")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[HILL_GIANT, COUNTERSPELL])
        .battlefield(
            P0,
            &[
                ONE_WITH_THE_MULTIVERSE,
                GRIZZLY_BEARS,
                ONE_WITH_THE_MULTIVERSE,
                ISLAND,
            ],
        )
        .battlefield(P1, &[YOKED_OX])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::Cast {
            player: P0,
            card: HILL_GIANT,
            face: FaceIx::FRONT,
            costs: Castings::NONE.with_keyed(3),
        }]),
];
