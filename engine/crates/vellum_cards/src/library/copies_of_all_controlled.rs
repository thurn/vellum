//! Every spell a player controls copied, then every other activated and triggered ability they
//! control: both groups are what was on the stack before any copy was, the copies of the spells
//! resolve last, and a copy may be given a new target for one that has gone ([CR 707.10c]).
//!
//! [CR 707.10c]: https://yawgatog.com/resources/magic-rules/#R70710c

use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{Action, Assertion, ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const ULALEK: &str = names::ULALEK_FUSED_ATROCITY;
const GUTTERSNIPE: &str = names::GUTTERSNIPE;
const SORCERER: &str = names::PRODIGAL_SORCERER;
const BEHEMOTH: &str = names::DROWNYARD_BEHEMOTH;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = names::GRIZZLY_BEARS;
const MOUNTAIN: &str = names::MOUNTAIN;
const WASTES: &str = names::WASTES;
const THIRD: Player = Player(Seat::P2);

/// {9} for the Behemoth and {C}{C} for Ulalek.
const WASTES_FOR_BOTH: &[Permanent] = &[Permanent::new(WASTES); 11];

const ULALEK_COPIES: &[Scenario] = &[
    Scenario::new("Ulalek copies two spells, then an activated and a triggered ability")
        .interaction(&[GUTTERSNIPE, SORCERER, BEHEMOTH, BOLT])
        .seats(3)
        .battlefield(P0, &[ULALEK, GUTTERSNIPE, SORCERER, MOUNTAIN])
        .permanents(P0, WASTES_FOR_BOTH)
        .hand(P0, &[BOLT, BEHEMOTH])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.activates(SORCERER, 0),
            ME.targets_player(THIRD),
            stack(3),
            ME.casts(BEHEMOTH),
            stack(5),
            Resolve,
            ME.answers(DecisionKind::YesNo, Pick::Yes),
            ME.picks(BEHEMOTH),
            ME.targets_player(THEM),
            ME.picks(SORCERER),
            ME.targets_player(THIRD),
            stack(8),
            // The copies of the abilities are above those of the spells.
            Resolve,
            THEM.life(18),
            THIRD.life(18),
            Resolve,
            THIRD.life(17),
            Resolve,
            THEM.life(15),
            // The copy of a permanent spell becomes a token.
            Resolve,
            ME.controls(BEHEMOTH, 1),
            stack(4),
            Resolve,
            ME.controls(BEHEMOTH, 2),
            Resolve,
            THIRD.life(16),
            Resolve,
            THEM.life(13),
            THIRD.life(14),
            Resolve,
            THEM.life(10),
        ]),
    // Forge's Ulalek copies its own resolving ability too, which then does nothing for want of
    // mana, so this scenario counts nothing on the stack.
    Scenario::new("Ulalek copies two spells and an activated ability, and each does its part")
        .interaction(&[SORCERER, BEHEMOTH, BOLT])
        .seats(3)
        .battlefield(P0, &[ULALEK, SORCERER, MOUNTAIN])
        .permanents(P0, WASTES_FOR_BOTH)
        .hand(P0, &[BOLT, BEHEMOTH])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.activates(SORCERER, 0),
            ME.targets_player(THIRD),
            ME.casts(BEHEMOTH),
            Resolve,
            ME.answers(DecisionKind::YesNo, Pick::Yes),
            ME.picks(BEHEMOTH),
            ME.targets_player(THIRD),
            ME.targets_player(THEM),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.controls(BEHEMOTH, 2),
            THEM.life(16),
            THIRD.life(16),
        ]),
    Scenario::new("a copy of an ability whose target died is given a new target")
        .interaction(&[SORCERER, BEHEMOTH, BOLT])
        .seats(3)
        .battlefield(P0, &[ULALEK, SORCERER, MOUNTAIN])
        .permanents(P0, WASTES_FOR_BOTH)
        .hand(P0, &[BOLT, BEHEMOTH])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(SORCERER, 0),
            ME.targets(BEARS),
            ME.casts(BEHEMOTH),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.answers(DecisionKind::YesNo, Pick::Yes),
            ME.targets_player(THIRD),
            stack(4),
            Resolve,
            THIRD.life(19),
            Resolve,
            ME.controls(BEHEMOTH, 1),
            Resolve,
            ME.controls(BEHEMOTH, 2),
            // The original's only target is still gone.
            Resolve,
            THEM.life(20),
            THIRD.life(19),
        ]),
    Scenario::new("Ulalek copies nothing if {C}{C} is not paid")
        .interaction(&[SORCERER, BEHEMOTH])
        .seats(3)
        .battlefield(P0, &[ULALEK, SORCERER])
        .permanents(P0, WASTES_FOR_BOTH)
        .hand(P0, &[BEHEMOTH])
        .actions(&[
            ME.activates(SORCERER, 0),
            ME.targets_player(THIRD),
            ME.casts(BEHEMOTH),
            stack(3),
            Resolve,
            ME.answers(DecisionKind::YesNo, Pick::No),
            stack(2),
            Resolve,
            ME.controls(BEHEMOTH, 1),
            Resolve,
            THIRD.life(19),
        ]),
];

/// Each symbol is paid with one mana of its color or one colorless mana (see CR 107.4e): "Each one
/// represents a cost that can be paid in one of two ways, as represented by the two halves of the
/// symbol."
const ULALEK_COST: &[Scenario] = &[
    paid_with("Ulalek is cast with five colorless mana", &[WASTES; 5]),
    paid_with(
        "Ulalek is cast with one mana of each color",
        &[
            names::PLAINS,
            names::ISLAND,
            names::SWAMP,
            MOUNTAIN,
            names::FOREST,
        ],
    ),
    // XMage and Forge pay each symbol in turn with {C} while any is left, so the lands of a color
    // here are those of the last symbols.
    paid_with(
        "Ulalek is cast with red, green and colorless mana",
        &[WASTES, WASTES, WASTES, MOUNTAIN, names::FOREST],
    ),
    unpaid_with(
        "one symbol of Ulalek's cost takes white mana, so two white mana are one too many",
        &[names::PLAINS, names::PLAINS, WASTES, WASTES, WASTES],
    ),
];

const fn paid_with(name: &'static str, lands: &'static [&'static str]) -> Scenario {
    const PAID: &[Action] = &[ME.casts(ULALEK), Resolve, ME.controls(ULALEK, 1)];
    Scenario::new(name)
        .hand(P0, &[ULALEK])
        .battlefield(P0, lands)
        .actions(PAID)
}

const fn unpaid_with(name: &'static str, lands: &'static [&'static str]) -> Scenario {
    const UNPAID: &[Action] = &[
        advance_to(1, TurnStep::PrecombatMain),
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: ULALEK,
            available: false,
        }),
    ];
    Scenario::new(name)
        .hand(P0, &[ULALEK])
        .battlefield(P0, lands)
        .actions(UNPAID)
}

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(ULALEK, ULALEK_COPIES), (ULALEK, ULALEK_COST)];
