//! Costs of activated abilities that take something of the player's or read what they chose:
//! life equal to X, the whole hand, a creature that settles X, and a cost that the target's
//! colors lower ([CR 602.2b]): "The remainder of the process for activating an ability is
//! identical to the process for casting a spell listed in rules 601.2b–i."
//!
//! [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::prelude::{
    Action, Assertion, DecisionKind, ME, P0, P1, Resolve, Scenario, THEM, advance_to,
};

use crate::{names, props};

const KRUMAR: &str = names::KRUMAR_INITIATE;
const SUMMONS: &str = names::REVERBERATING_SUMMONS;
const SIDISI: &str = names::SIDISI_REGENT_OF_THE_MIRE;
const BLADE: &str = names::DRAGONFIRE_BLADE;
const GUIDE: &str = names::SIMIAN_SPIRIT_GUIDE;
const BEARS: &str = props::GREEN_CREATURE.card;
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
const GEIST: &str = props::FLIER.card;
const ORNITHOPTER: &str = props::COLORLESS_CREATURE.card;
const ELVES: &str = names::LLANOWAR_ELVES;
const SPIRIT: &str = "Spirit Token";
const QUEEN: &str = names::SLIVER_QUEEN;

/// "{X}{B}, {T}, Pay X life": one X for the mana and the life ([CR 107.3a]).
///
/// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
pub const LIFE: &[Scenario] = &[
    Scenario::new("Krumar Initiate pays X mana and X life with one X")
        .battlefield(
            P0,
            &[
                KRUMAR,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .actions(&[
            ME.activates(KRUMAR, 0),
            ME.x(3),
            ME.life(17),
            ME.tapped(names::SWAMP, 4),
            Resolve,
            ME.yes(),
            ME.counters(KRUMAR, CounterKind::PlusOne, 3),
            ME.life(17),
        ]),
    // Five Swamps could pay for an X of 4, and 2 life for one of 2 (see CR 118.3).
    Scenario::new("X is no more than the life of the player who pays X life")
        .battlefield(
            P0,
            &[
                KRUMAR,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .life(P0, 2)
        .actions(&[
            ME.activates(KRUMAR, 0),
            ME.deciding(DecisionKind::X, 3),
            ME.x(1),
            ME.life(1),
            Resolve,
            ME.yes(),
            ME.pt(KRUMAR, 3, 3),
        ]),
];

/// "Discard your hand": every card in it, which may be none.
pub const HAND: &[Scenario] = &[
    Scenario::new("Discarding a hand of two cards is a cost paid before two cards are drawn")
        .battlefield(P0, &[SUMMONS, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[BEARS, GEIST])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.activates(SUMMONS, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, GEIST, 1),
            ME.has(Zone::Graveyard, SUMMONS, 1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 2),
        ]),
    Scenario::new("An empty hand pays for discarding your hand")
        .battlefield(P0, &[SUMMONS, names::MOUNTAIN, names::MOUNTAIN])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.activates(SUMMONS, 1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 2),
        ]),
    // Mana abilities come before costs are paid (see CR 601.2g), so the Guide's mana is made
    // while it is still in the hand.
    Scenario::new("A card in hand makes mana before the hand is discarded as a cost")
        .interaction(&[GUIDE])
        .battlefield(P0, &[SUMMONS, names::MOUNTAIN])
        .hand(P0, &[GUIDE, BEARS])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.activates(SUMMONS, 1),
            ME.has(Zone::Exile, GUIDE, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 2),
        ]),
];

/// "If you've cast two or more spells this turn, this enchantment becomes a 3/3 Monk creature with
/// haste in addition to its other types until end of turn."
pub const TWO_SPELLS: &[Scenario] = &[
    Scenario::new("Two spells make an enchantment a 3/3 with haste that turn alone")
        .battlefield(P0, &[SUMMONS])
        .hand(P0, &[ORNITHOPTER, ORNITHOPTER])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(ORNITHOPTER),
            Resolve,
            ME.casts(ORNITHOPTER),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.pt(SUMMONS, 3, 3),
            ME.passes(),
            ME.attacks_with(SUMMONS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            advance_to(2, TurnStep::PrecombatMain),
            ME.creature(SUMMONS, false),
        ]),
    Scenario::new("One spell leaves an enchantment that asks for two as it is")
        .battlefield(P0, &[SUMMONS])
        .hand(P0, &[ORNITHOPTER, names::ISLAND])
        .actions(&[
            ME.casts(ORNITHOPTER),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.creature(SUMMONS, false),
        ]),
];

/// "Sacrifice a creature you control with mana value X other than Sidisi": the creature settles
/// X, and the target has one more.
pub const SACRIFICE: &[Scenario] = &[
    Scenario::new("The sacrificed creature's mana value plus 1 is the mana value of the target")
        .interaction(&[ELVES])
        .battlefield(P0, &[SIDISI, BEARS, ORNITHOPTER])
        .graveyard(P0, &[GEIST, ELVES])
        .actions(&[
            ME.activates(SIDISI, 0),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.controls(GEIST, 1),
            ME.controls(ORNITHOPTER, 1),
            ME.has(Zone::Graveyard, ELVES, 1),
        ]),
    // Nothing in the graveyard has mana value 1, so the Ornithopter can't be sacrificed for it.
    Scenario::new("Only a creature whose mana value leaves a target can be sacrificed for X")
        .battlefield(P0, &[SIDISI, ORNITHOPTER, BEARS])
        .graveyard(P0, &[GEIST])
        .actions(&[
            ME.activates(SIDISI, 0),
            ME.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.controls(GEIST, 1),
            ME.controls(ORNITHOPTER, 1),
        ]),
    // A token that copies nothing has mana value 0 (see CR 202.3a).
    Scenario::new("A creature token sacrificed for X makes X 0")
        .interaction(&[ELVES, KRUMAR])
        .battlefield(P0, &[SIDISI, KRUMAR, names::SWAMP, names::SWAMP])
        .graveyard(P0, &[ELVES])
        .actions(&[
            ME.activates(KRUMAR, 0),
            ME.x(1),
            Resolve,
            ME.no(),
            ME.controls(SPIRIT, 1),
            // Krumar Initiate has mana value 2, and no card in the graveyard has 3.
            ME.activates(SIDISI, 0),
            ME.controls(SPIRIT, 0),
            Resolve,
            ME.controls(ELVES, 1),
            ME.controls(KRUMAR, 1),
        ]),
    // Sidisi's own mana value is 2, one less than the Geist's, and the Ornithopter's is 0.
    Scenario::new("Sidisi can't be sacrificed for her own ability")
        .interaction(&[ELVES])
        .battlefield(P0, &[SIDISI, ORNITHOPTER])
        .graveyard(P0, &[GEIST, ELVES])
        .actions(&[
            ME.activates(SIDISI, 0),
            ME.has(Zone::Graveyard, ORNITHOPTER, 1),
            Resolve,
            ME.controls(ELVES, 1),
            ME.controls(SIDISI, 1),
        ]),
];

/// "This ability costs {1} less to activate for each color of the creature it targets."
pub const COLORS: &[Scenario] = &[
    Scenario::new("Equipping a creature of two colors costs {2} less")
        .battlefield(P0, &[BLADE, WATCHWOLF, BEARS, names::SWAMP, names::SWAMP])
        .actions(&[
            // Two Swamps pay for the Watchwolf alone, so it is the one target.
            ME.activates(BLADE, 1),
            ME.tapped(names::SWAMP, 2),
            Resolve,
            ME.pt(WATCHWOLF, 5, 5),
        ]),
    Scenario::new("Equipping a creature of five colors costs nothing")
        .interaction(&[QUEEN])
        .battlefield(P0, &[BLADE, QUEEN])
        .actions(&[ME.activates(BLADE, 1), Resolve, ME.pt(QUEEN, 9, 9)]),
    Scenario::new("Equipping a colorless creature costs all of {4}")
        .battlefield(
            P0,
            &[BLADE, ORNITHOPTER, names::SWAMP, names::SWAMP, names::SWAMP],
        )
        // The land in hand keeps P0's priority a decision.
        .hand(P0, &[names::ISLAND])
        .actions(&[ME.can_activate(BLADE, false)]),
];

/// Hexproof from monocolored ([CR 702.11d]) refuses a source of exactly one color.
///
/// [CR 702.11d]: https://yawgatog.com/resources/magic-rules/#R70211d
pub const MONOCOLORED: &[Scenario] =
    &[
        Scenario::new(
            "Hexproof from monocolored refuses a black spell and not a black and red one",
        )
        .interaction(&[QUEEN, names::MURDER, names::TERMINATE])
        .battlefield(P0, &[BLADE, QUEEN])
        .battlefield(
            P1,
            &[names::SWAMP, names::SWAMP, names::SWAMP, names::MOUNTAIN],
        )
        .hand(P1, &[names::MURDER, names::TERMINATE])
        .actions(&[
            ME.activates(BLADE, 1),
            Resolve,
            ME.passes(),
            Action::assert(Assertion::CastAvailable {
                player: P1,
                card: names::MURDER,
                zone: Zone::Hand,
                available: false,
            }),
            THEM.casts(names::TERMINATE),
            ME.has(Zone::Graveyard, QUEEN, 1),
        ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KRUMAR, LIFE),
    (SUMMONS, HAND),
    (SUMMONS, TWO_SPELLS),
    (SIDISI, SACRIFICE),
    (BLADE, COLORS),
    (BLADE, MONOCOLORED),
];
